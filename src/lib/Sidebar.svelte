<script lang="ts">
  // Sidebar: brand (drag region) · preset list (pick = apply + open Color) ·
  // Games / Settings nav · live status card (GPU, in front, hotkeys).
  import { onMount, tick } from "svelte";
  import { getVersion } from "@tauri-apps/api/app";
  import { Plus, Lock, Link2, Pencil, Copy, Trash2, Gamepad2, Settings, FilePlus, AppWindow } from "lucide-svelte";
  import { app } from "./state.svelte";
  import ContextMenu, { type MenuItem } from "./ContextMenu.svelte";

  let version = $state("");
  onMount(() => {
    getVersion().then((v) => (version = v)).catch(() => {});
  });

  let newOpen = $state(false);
  let menu = $state<{ x: number; y: number; items: MenuItem[] } | null>(null);
  let list = $state<HTMLElement>();

  // Keep the applied preset in view (hotkey cycle, auto-switch, new preset).
  $effect(() => {
    void app.active;
    void app.presets.length;
    tick().then(() => list?.querySelector<HTMLElement>(".preset.applied")?.scrollIntoView({ block: "nearest" }));
  });

  function open(slot: string) {
    app.renaming = false;
    app.setView("color");
    void app.pickPreset(slot);
  }
  // Rename and Bind act on the active preset, so only continue once `slot`
  // really is active (pickPreset can bail while busy, or fail).
  async function selectThen(slot: string, then: () => void) {
    app.setView("color");
    await app.pickPreset(slot);
    if (app.active === slot) then();
  }

  function openMenu(slot: string, e: MouseEvent) {
    e.preventDefault();
    const p = app.presets.find((x) => x.slot === slot);
    if (!p) return;
    if (slot === "Normal") {
      menu = {
        x: e.clientX,
        y: e.clientY,
        items: [
          { label: "Native baseline (locked)", icon: Lock, disabled: true },
          { label: "Duplicate", icon: Copy, run: () => void app.duplicatePreset(slot) },
        ],
      };
      return;
    }
    menu = {
      x: e.clientX,
      y: e.clientY,
      items: [
        { label: "Rename", icon: Pencil, run: () => void selectThen(slot, () => (app.renaming = true)) },
        { label: "Duplicate", icon: Copy, run: () => void app.duplicatePreset(slot) },
        {
          label: p.exe ? `Unbind ${p.exe}` : "Bind to a game…",
          icon: Link2,
          run: () => {
            if (p.exe) void app.bindPreset(slot, null);
            else void selectThen(slot, () => (app.picker = "bind"));
          },
        },
        { sep: true, label: "" },
        { label: "Delete", icon: Trash2, danger: true, run: () => void app.deletePreset(slot) },
      ],
    };
  }

  function newBlank() {
    newOpen = false;
    app.setView("color");
    void app.createPreset();
  }
  function newFromGame() {
    newOpen = false;
    app.picker = "create";
  }

  const vendorText = $derived(app.vendor === "nvidia" ? "NVIDIA" : app.vendor === "amd" ? "AMD" : "Gamma only");
  const vendorTip = $derived(
    app.vendor === "nvidia"
      ? "NVIDIA driver: gamma + digital vibrance"
      : app.vendor === "amd"
        ? "AMD driver: gamma + saturation"
        : "No vibrance driver found: gamma, brightness and contrast still work",
  );
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && (newOpen = false)} />

<aside class="sidebar">
  <div class="brand" data-tauri-drag-region>
    <img class="logo" src="/favicon.png" alt="" draggable="false" />
    <span class="name" data-tauri-drag-region>EXFIL</span>
    {#if version}<span class="ver mono" data-tauri-drag-region>v{version}</span>{/if}
  </div>

  <div class="sec">
    <span class="sec-title">Presets</span>
    <div class="new-wrap">
      <button class="btn ghost icon sm" title="New preset" aria-label="New preset" aria-haspopup="menu" onclick={() => (newOpen = !newOpen)}>
        <Plus size={16} />
      </button>
      {#if newOpen}
        <button class="backdrop clear" aria-label="Close" onclick={() => (newOpen = false)}></button>
        <div class="menu new-menu" role="menu">
          <button class="menu-item" role="menuitem" onclick={newBlank}><FilePlus size={15} /> Blank preset</button>
          <button class="menu-item" role="menuitem" onclick={newFromGame}><AppWindow size={15} /> From a running game…</button>
        </div>
      {/if}
    </div>
  </div>

  <div class="list" bind:this={list} role="listbox" aria-label="Presets">
    {#each app.presets as p (p.slot)}
      {@const applied = p.slot === app.active}
      <button
        class="preset"
        class:applied
        class:selected={applied && app.view === "color"}
        role="option"
        aria-selected={applied}
        style="--sw: {app.accentFor(p.slot)}"
        title={p.exe ? `${p.name} · switches in with ${p.exe}` : p.name}
        onclick={() => open(p.slot)}
        ondblclick={() => p.slot !== "Normal" && void selectThen(p.slot, () => (app.renaming = true))}
        oncontextmenu={(e) => openMenu(p.slot, e)}
      >
        <span class="dot"></span>
        <span class="label">{p.name}</span>
        {#if p.slot === "Normal"}
          <span class="tag"><Lock size={12} /></span>
        {:else if p.exe}
          <span class="tag" class:live={app.inFront === p.exe}><Link2 size={12} /></span>
        {/if}
      </button>
    {/each}
  </div>

  <nav class="nav" aria-label="Sections">
    <button class="nav-item" class:selected={app.view === "games"} aria-current={app.view === "games" ? "page" : undefined} onclick={() => app.setView("games")}>
      <Gamepad2 size={17} strokeWidth={1.8} />
      <span class="label">Games</span>
      {#if app.inFrontBound}<span class="pip ok" title="A bound game is in front"></span>{/if}
      {#if app.bindings.length}<span class="count mono">{app.bindings.length}</span>{/if}
    </button>
    <button class="nav-item" class:selected={app.view === "settings"} aria-current={app.view === "settings" ? "page" : undefined} onclick={() => app.setView("settings")}>
      <Settings size={17} strokeWidth={1.8} />
      <span class="label">Settings</span>
      {#if app.updateMeta}<span class="pip accent" title="Update ready"></span>{/if}
    </button>
  </nav>

  <div class="status">
    <div class="srow" title={vendorTip}>
      <span class="sdot" class:on={!!app.vendor}></span>
      <span class="sk">{vendorText}</span>
      <span class="sv mono">{app.outputBits}-bit</span>
    </div>
    <div class="srow" title="The program in front right now">
      <span class="sdot" class:ok={app.inFrontBound}></span>
      <span class="sk">In front</span>
      <span class="sv mono" class:okc={app.inFrontBound}>{app.inFront ?? "desktop"}</span>
    </div>
    {#if app.hotkeys}
      <div class="keys" title="Ctrl+Shift+F9 cycles presets · Ctrl+Shift+F10 snaps to Normal">
        <kbd>F9</kbd><span>cycle</span><kbd>F10</kbd><span>normal</span>
      </div>
    {/if}
  </div>
</aside>

{#if menu}
  <ContextMenu x={menu.x} y={menu.y} items={menu.items} onclose={() => (menu = null)} />
{/if}

<style>
  .sidebar {
    width: 228px;
    flex: 0 0 228px;
    display: flex;
    flex-direction: column;
    padding: 0 10px 10px;
    background: var(--bg-sidebar);
    border-right: 1px solid var(--line);
    min-height: 0;
  }
  .brand {
    height: 52px;
    flex: 0 0 52px;
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 0 6px;
  }
  .logo {
    width: 24px;
    height: 24px;
    border-radius: 7px;
    box-shadow: 0 0 14px -2px color-mix(in oklab, var(--accent) 45%, transparent);
    -webkit-user-drag: none;
  }
  .name {
    font-size: 14px;
    font-weight: 650;
    letter-spacing: 0.06em;
    color: var(--fg);
  }
  .ver {
    margin-left: auto;
    padding: 2px 6px;
    border-radius: 99px;
    background: oklch(1 0 0 / 0.05);
    font-size: 10.5px;
    color: var(--fg-faint);
  }

  .sec {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 8px 4px 6px 8px;
  }
  .sec-title {
    font-size: 12px;
    font-weight: 500;
    color: var(--fg-faint);
  }
  .new-wrap {
    position: relative;
  }
  .new-menu {
    top: calc(100% + 4px);
    left: -6px;
    min-width: 210px;
  }

  .list {
    flex: 1;
    min-height: 60px;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 2px;
    margin: 0 -4px;
    padding: 0 4px 6px;
  }
  .preset,
  .nav-item {
    position: relative;
    flex: 0 0 auto;
    display: flex;
    align-items: center;
    gap: 10px;
    height: 34px;
    padding: 0 10px;
    border: 0;
    border-radius: var(--r-sm);
    background: transparent;
    color: var(--fg-muted);
    font-size: 13px;
    text-align: left;
    transition:
      background 120ms var(--ease),
      color 120ms var(--ease);
  }
  .preset:hover,
  .nav-item:hover {
    background: oklch(1 0 0 / 0.045);
    color: var(--fg-2);
  }
  .preset.applied {
    color: var(--fg);
    font-weight: 500;
  }
  .preset.selected,
  .nav-item.selected {
    background: oklch(1 0 0 / 0.075);
    color: var(--fg);
    box-shadow: inset 0 0 0 1px oklch(1 0 0 / 0.05);
  }
  .dot {
    width: 9px;
    height: 9px;
    flex: 0 0 9px;
    border-radius: 50%;
    background: color-mix(in oklab, var(--sw) 55%, var(--surface-3));
    transition:
      background 160ms var(--ease),
      box-shadow 160ms var(--ease);
  }
  .preset.applied .dot {
    background: var(--sw);
    box-shadow:
      0 0 0 3px color-mix(in oklab, var(--sw) 22%, transparent),
      0 0 10px color-mix(in oklab, var(--sw) 60%, transparent);
  }
  .label {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .tag {
    display: inline-flex;
    color: var(--fg-faint);
  }
  .tag.live {
    color: var(--ok);
  }

  .nav {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 8px 0;
    border-top: 1px solid var(--line);
  }
  .nav-item {
    gap: 11px;
  }
  .nav-item :global(svg) {
    flex-shrink: 0;
  }
  .nav-item.selected :global(svg) {
    color: var(--accent);
  }
  .count {
    padding: 1px 7px;
    border-radius: 99px;
    background: oklch(1 0 0 / 0.07);
    font-size: 11px;
    color: var(--fg-muted);
  }
  .pip {
    width: 7px;
    height: 7px;
    border-radius: 50%;
  }
  .pip.ok {
    background: var(--ok);
    color: var(--ok);
    animation: pulse 2s var(--ease) infinite;
  }
  .pip.accent {
    background: var(--accent);
    color: var(--accent);
    animation: pulse 2s var(--ease) infinite;
  }

  .status {
    display: flex;
    flex-direction: column;
    gap: 7px;
    padding: 11px 12px;
    border-radius: var(--r);
    background: oklch(1 0 0 / 0.028);
    border: 1px solid var(--line);
    font-size: 12px;
  }
  .srow {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }
  .sdot {
    width: 6px;
    height: 6px;
    flex: 0 0 6px;
    border-radius: 50%;
    background: var(--fg-faint);
  }
  .sdot.on {
    background: var(--info);
    box-shadow: 0 0 8px color-mix(in oklab, var(--info) 70%, transparent);
  }
  .sdot.ok {
    background: var(--ok);
    box-shadow: 0 0 8px color-mix(in oklab, var(--ok) 70%, transparent);
  }
  .sk {
    color: var(--fg-muted);
    white-space: nowrap;
  }
  .sv {
    flex: 1;
    min-width: 0;
    text-align: right;
    font-size: 11px;
    color: var(--fg-2);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .sv.okc {
    color: var(--ok);
  }
  .keys {
    display: flex;
    align-items: center;
    gap: 5px;
    padding-top: 7px;
    border-top: 1px solid var(--line);
    font-size: 11px;
    color: var(--fg-faint);
  }
  .keys kbd {
    height: 18px;
    font-size: 10px;
  }
  .keys span + kbd {
    margin-left: 4px;
  }
</style>
