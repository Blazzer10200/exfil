<script lang="ts">
  // SETTINGS: one scrolling column of grouped cards (General · Global hotkeys
  // · Data · About). Each row is a label + description and one control.
  import { onMount } from "svelte";
  import { getVersion } from "@tauri-apps/api/app";
  import { open as openDialog, save as saveDialog } from "@tauri-apps/plugin-dialog";
  import { ExternalLink, Download, Upload } from "lucide-svelte";
  import { exportPresets, getAutostart, importPresets, listMonitors, openUrl, setAutostart, setDither, setHdr, setHotkeys, setMonitors, uninstallApp, type MonitorRow } from "./api";
  import { app } from "./state.svelte";
  import { toast, reason } from "./toast.svelte";
  import Titlebar from "./Titlebar.svelte";
  import ArmChip from "./ArmChip.svelte";
  import MonitorTune from "./MonitorTune.svelte";

  let autostart = $state(false);
  let version = $state("");
  let uninstallErr = $state("");
  let monitors = $state<MonitorRow[]>([]);
  let tuning = $state<string | null>(null); // monitor id whose Tune panel is open

  onMount(() => {
    getAutostart().then((v) => (autostart = v)).catch(() => {});
    getVersion().then((v) => (version = v)).catch(() => {});
    listMonitors().then((m) => (monitors = m)).catch((e) => toast.error(`Couldn't read monitors: ${reason(e)}`));
  });

  // Presets colour the ticked monitors; the rest stay native. Ticking every
  // monitor is stored as [] ("all"), so a new monitor joins in by default.
  async function toggleMonitor(m: MonitorRow) {
    const ids = monitors.filter((x) => (x.id === m.id ? !x.colored : x.colored)).map((x) => x.id);
    if (!ids.length) {
      toast.error("Keep at least one monitor on");
      return;
    }
    try {
      monitors = await setMonitors(ids.length === monitors.length ? [] : ids);
      await app.refreshStatus();
    } catch (e) {
      toast.error(`Couldn't change monitors: ${reason(e)}`);
      // The backend may have kept part of the change: show what it has now.
      monitors = await listMonitors().catch(() => monitors);
    }
  }
  // AMD vibrance can't be aimed at one monitor yet, so it still reaches all of them.
  let hdrBusy = $state(false);
  async function toggleHdr(m: MonitorRow) {
    hdrBusy = true;
    try {
      monitors = await setHdr(m.id, !m.hdr);
    } catch (e) {
      toast.error(`Couldn't switch HDR: ${reason(e)}`);
      monitors = await listMonitors().catch(() => monitors);
    } finally {
      hdrBusy = false;
    }
  }
  const monitorNote = (m: MonitorRow) =>
    m.hdr
      ? "HDR is on: vibrance applies, gamma stays neutral"
      : m.colored
        ? "Gets your presets"
        : app.status?.vendor === "amd"
          ? "Gamma stays native (AMD vibrance still applies)"
          : "Stays native";

  async function toggleAutostart() {
    try {
      autostart = await setAutostart(!autostart);
    } catch (e) {
      toast.error(`Couldn't change autostart: ${reason(e)}`);
    }
  }
  async function toggleHotkeys() {
    try {
      app.hotkeys = await setHotkeys(!app.hotkeys);
    } catch (e) {
      toast.error(`Couldn't change hotkeys: ${reason(e)}`);
    }
  }
  async function toggleDither() {
    try {
      app.dither = await setDither(!app.dither);
    } catch (e) {
      toast.error(`Couldn't change dithering: ${reason(e)}`);
    }
  }
  async function doExport() {
    try {
      const path = await saveDialog({ defaultPath: "exfil-presets.json", filters: [{ name: "EXFIL presets", extensions: ["json"] }] });
      if (!path) return;
      await exportPresets(path);
      toast.ok("Presets exported");
    } catch (e) {
      toast.error(`Export failed: ${reason(e)}`);
    }
  }
  async function doImport() {
    try {
      const picked = await openDialog({ multiple: false, directory: false, filters: [{ name: "EXFIL presets", extensions: ["json"] }] });
      if (typeof picked !== "string") return;
      const store = await importPresets(picked);
      app.presets = store.presets;
      app.active = store.active;
      toast.ok("Presets imported");
    } catch (e) {
      toast.error(`Import failed: ${reason(e)}`);
    }
  }
  async function uninstall() {
    uninstallErr = "";
    try {
      await uninstallApp();
    } catch (e) {
      uninstallErr = reason(e);
    }
  }
  const HOTKEYS = [
    ["Cycle presets", "Includes Normal, so it doubles as on/off", "F9"],
    ["Snap to Normal", "Native gamma and vibrance, instantly", "F10"],
  ];
</script>

<Titlebar title="Settings" sub="Startup, hotkeys, presets and updates" />

<div class="body">
  <div class="col">
    <section>
      <h2 class="eyebrow">General</h2>
      <div class="group card">
        <div class="row">
          <span class="txt"><span class="t">Start with Windows</span><span class="d">Launches hidden in the tray when you sign in</span></span>
          <button class="switch" class:on={autostart} role="switch" aria-checked={autostart} aria-label="Start with Windows" onclick={toggleAutostart}></button>
        </div>
        <div class="row">
          <span class="txt"><span class="t">Close hides to tray</span><span class="d">The window's close button hides EXFIL. Quit from the tray menu.</span></span>
          <button class="switch on" role="switch" aria-checked="true" disabled aria-label="Close hides to tray"></button>
        </div>
        <div class="row">
          <span class="txt"><span class="t">Background texture</span><span class="d">A faint dot grid behind the pages</span></span>
          <button class="switch" class:on={app.grid} role="switch" aria-checked={app.grid} aria-label="Background texture" onclick={() => app.setGrid(!app.grid)}></button>
        </div>
        <div class="row">
          <span class="txt">
            <span class="t">Smooth gradients</span>
            <span class="d">{app.status?.dither_supported ? "NVIDIA driver dithering hides the banding a preset can cause" : "Needs an NVIDIA GPU"}</span>
          </span>
          <button class="switch" class:on={app.dither} role="switch" aria-checked={app.dither} disabled={!app.status?.dither_supported} aria-label="Smooth gradients" onclick={toggleDither}></button>
        </div>
      </div>
    </section>

    {#if monitors.length}
      <section>
        <h2 class="eyebrow">Monitors</h2>
        <div class="group card">
          {#each monitors as m (m.id)}
            <div class="row" class:off={!m.colored}>
              <span class="txt">
                <span class="t">{m.name} <span class="ver mono">{m.gdi.replace("\\\\.\\", "")}{m.primary ? " · main" : ""}</span></span>
                <span class="d">{monitorNote(m)}</span>
              </span>
              {#if m.hdr_capable}
                <button class="btn sm" class:primary={m.hdr} disabled={hdrBusy} title="Windows HDR for this monitor only" onclick={() => toggleHdr(m)}>HDR {m.hdr ? "on" : "off"}</button>
              {/if}
              <button class="btn sm" class:primary={tuning === m.id} onclick={() => (tuning = tuning === m.id ? null : m.id)}>Tune</button>
              <span class="sw-label">Presets</span>
              <button class="switch" class:on={m.colored} role="switch" aria-checked={m.colored} aria-label="Apply presets to {m.name}" title="Apply your presets (vibrance and gamma) to this monitor" onclick={() => toggleMonitor(m)}></button>
            </div>
            {#if tuning === m.id}<MonitorTune gdi={m.gdi} id={m.id} hdr={m.hdr} />{/if}
          {/each}
        </div>
      </section>
    {/if}

    <section>
      <h2 class="eyebrow">Global hotkeys</h2>
      <div class="group card">
        <div class="row">
          <span class="txt"><span class="t">Enable hotkeys</span><span class="d">Work from anywhere, even in a game</span></span>
          <button class="switch" class:on={app.hotkeys} role="switch" aria-checked={app.hotkeys} aria-label="Global hotkeys" onclick={toggleHotkeys}></button>
        </div>
        {#each HOTKEYS as [t, d, k]}
          <div class="row" class:off={!app.hotkeys}>
            <span class="txt"><span class="t">{t}</span><span class="d">{d}</span></span>
            <span class="keys"><kbd>Ctrl</kbd><kbd>Shift</kbd><kbd class="f">{k}</kbd></span>
          </div>
        {/each}
      </div>
    </section>

    <section>
      <h2 class="eyebrow">Data</h2>
      <div class="group card">
        <div class="row">
          <span class="txt">
            <span class="t">Presets</span>
            <span class="d">Stored in <span class="mono">%APPDATA%\exfil-v2</span>. Import adds, it never overwrites.</span>
          </span>
          <span class="acts">
            <button class="btn sm" onclick={doImport}><Download size={14} /> Import</button>
            <button class="btn sm" onclick={doExport}><Upload size={14} /> Export</button>
          </span>
        </div>
      </div>
    </section>

    <section>
      <h2 class="eyebrow">About</h2>
      <div class="group card">
        <div class="row about">
          <img class="icon" src="/favicon.png" alt="" draggable="false" />
          <span class="txt">
            <span class="t big">EXFIL {#if version}<span class="ver mono">v{version}</span>{/if}</span>
            <span class="d">Per-game color presets. MIT licensed.</span>
          </span>
          <button class="btn sm" onclick={() => void openUrl("https://github.com/Blazzer10200/exfil")}><ExternalLink size={14} /> GitHub</button>
        </div>
        <div class="row" class:ready={!!app.updateMeta}>
          <span class="txt">
            <span class="t">{app.updateMeta ? `Update ready: v${app.updateMeta.version}` : "Updates"}</span>
            <span class="d">{app.updateMeta ? "Signature-verified. EXFIL restarts when it's done." : "Signed GitHub releases, installed in place"}</span>
          </span>
          {#if app.updatePhase === "installing"}
            <span class="progress"><span class="bar" style="width: {app.updateProgress}%"></span></span>
            <span class="pct mono">{app.updateProgress}%</span>
          {:else if app.updateMeta}
            <button class="btn primary sm" onclick={() => void app.installUpdate()}>Install update</button>
          {:else if app.updatePhase === "checking"}
            <span class="pct">Checking…</span>
          {:else if app.updatePhase === "none"}
            <span class="pct ok">Up to date</span>
          {:else}
            <button class="btn sm" onclick={() => void app.checkForUpdate()}>Check for updates</button>
          {/if}
        </div>
        <div class="row">
          <span class="txt">
            <span class="t red">Uninstall EXFIL</span>
            <span class="d" class:err={!!uninstallErr}>{uninstallErr || "Restores native color first, then removes the installed copy"}</span>
          </span>
          <ArmChip label="Uninstall…" size="sm" onconfirm={uninstall} />
        </div>
      </div>
    </section>
  </div>
</div>

<style>
  .body {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 2px 24px 28px;
  }
  .col {
    max-width: 680px;
    display: flex;
    flex-direction: column;
    gap: 22px;
  }
  section {
    display: flex;
    flex-direction: column;
    gap: 8px;
    animation: rise 240ms var(--ease) both;
  }
  section:nth-child(2) {
    animation-delay: 40ms;
  }
  section:nth-child(3) {
    animation-delay: 80ms;
  }
  section:nth-child(4) {
    animation-delay: 120ms;
  }
  .eyebrow {
    margin: 0 0 0 2px;
  }
  .group {
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 14px;
    min-height: 58px;
    padding: 10px 16px;
    transition: opacity 160ms var(--ease);
  }
  .row + .row {
    border-top: 1px solid var(--line);
  }
  .row.off {
    opacity: 0.45;
  }
  .row.ready {
    background: linear-gradient(90deg, var(--accent-soft), transparent 70%);
  }
  .txt {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .t {
    font-size: 13.5px;
    font-weight: 500;
    color: var(--fg);
  }
  .t.big {
    font-size: 15px;
    font-weight: 600;
  }
  .t.red {
    color: var(--danger);
  }
  .ver {
    margin-left: 4px;
    font-size: 12px;
    font-weight: 400;
    color: var(--fg-faint);
  }
  .d {
    font-size: 12px;
    color: var(--fg-muted);
  }
  .d.err {
    color: var(--danger);
  }
  .d .mono {
    font-size: 11.5px;
    color: var(--fg-2);
  }
  .sw-label {
    font-size: 11.5px;
    color: var(--fg-muted);
    margin-right: -6px;
  }
  .keys {
    display: inline-flex;
    gap: 4px;
  }
  kbd.f {
    color: var(--accent);
    border-color: color-mix(in oklab, var(--accent) 40%, transparent);
  }
  .acts {
    display: flex;
    gap: 6px;
  }
  .icon {
    width: 40px;
    height: 40px;
    border-radius: 10px;
    box-shadow: 0 6px 18px -6px color-mix(in oklab, var(--accent) 55%, transparent);
    -webkit-user-drag: none;
  }
  .progress {
    width: 120px;
    height: 6px;
    border-radius: 99px;
    background: oklch(1 0 0 / 0.09);
    overflow: hidden;
  }
  .bar {
    display: block;
    height: 100%;
    background: var(--accent-grad);
    transition: width 200ms var(--ease);
  }
  .pct {
    font-size: 12.5px;
    color: var(--accent);
  }
  .pct.ok {
    color: var(--ok);
  }
</style>
