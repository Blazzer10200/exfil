<script lang="ts">
  // COLOR: header (name · binding · actions) · live scene preview · four dial
  // cards · footer (shades readout · binding · revert / save). On wide
  // windows the dials move into a column beside the preview.
  import { Lock, Pencil, Copy, Link2, X, Layers, Check } from "lucide-svelte";
  import { app } from "./state.svelte";
  import Titlebar from "./Titlebar.svelte";
  import Dial from "./Dial.svelte";
  import InlineRename from "./InlineRename.svelte";
  import ArmChip from "./ArmChip.svelte";

  const SWATCHES = ["#ff4757", "#ffa502", "#fff200", "#2ed573", "#00e5ff", "#1e90ff", "#a55eea"];

  const sub = $derived(
    app.readOnly
      ? "Native color, locked. Duplicate it to tune your own."
      : app.current?.exe
        ? `Switches in automatically while ${app.current.exe} runs`
        : "Applied by hand, F9, or a game you bind it to",
  );
  const shadesTip = $derived(
    app.shades < 256
      ? `This preset keeps ${app.shades} of 256 shades on this ${app.outputBits}-bit signal. Merged shades can show as banding${
          app.dither ? "; driver dithering is on and smooths it." : "; turn on Smooth gradients in Settings to hide it."
        }`
      : "No shades lost",
  );

  // Leaving the view (or switching presets from the sidebar) ends a rename.
  $effect(() => () => (app.renaming = false));
</script>

<Titlebar>
  {#snippet heading()}
    {#if app.renaming && app.current}
      <InlineRename
        value={app.current.name}
        onsave={(n) => {
          app.renaming = false;
          void app.renamePreset(app.active, n);
        }}
        oncancel={() => (app.renaming = false)}
      />
    {:else}
      <div class="name-row" data-tauri-drag-region>
        <span class="swatch"></span>
        <h1 class="title" data-tauri-drag-region>{app.current?.name ?? "Normal"}</h1>
        {#if app.readOnly}<span class="badge"><Lock size={11} /> Native</span>{/if}
        {#if app.dirty}<span class="badge unsaved">Unsaved</span>{/if}
      </div>
    {/if}
    <p class="sub" data-tauri-drag-region>{sub}</p>
  {/snippet}
  {#snippet actions()}
    {#if app.readOnly}
      <button class="btn sm" onclick={() => void app.duplicatePreset(app.active)}><Copy size={14} /> Duplicate to edit</button>
    {:else if !app.renaming}
      <button class="btn ghost icon sm" title="Rename" aria-label="Rename" onclick={() => (app.renaming = true)}><Pencil size={15} /></button>
      <button class="btn ghost icon sm" title="Duplicate" aria-label="Duplicate" onclick={() => void app.duplicatePreset(app.active)}><Copy size={15} /></button>
      <ArmChip label="Delete" confirm="Delete?" size="sm" icon onconfirm={() => void app.deletePreset(app.active)} />
    {/if}
  {/snippet}
</Titlebar>

<div class="wrap">
  <div class="content">
    <section class="preview" style="--b: {app.dials.brightness}; --c: {app.dials.contrast}; --v: {app.vibranceNorm}">
      <svg class="scene" viewBox="0 0 1000 500" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
        <defs>
          <linearGradient id="sky" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0" stop-color="#1c2550" />
            <stop offset="0.38" stop-color="#5a4a8c" />
            <stop offset="0.62" stop-color="#e98f6a" />
            <stop offset="0.76" stop-color="#ffd48a" />
          </linearGradient>
          <radialGradient id="sun" cx="0.5" cy="0.5" r="0.5">
            <stop offset="0" stop-color="#fffbe6" />
            <stop offset="0.55" stop-color="#ffe08a" />
            <stop offset="1" stop-color="#ff9f43" />
          </radialGradient>
          <radialGradient id="halo" cx="0.5" cy="0.5" r="0.5">
            <stop offset="0" stop-color="#ffd27a" stop-opacity="0.55" />
            <stop offset="1" stop-color="#ffd27a" stop-opacity="0" />
          </radialGradient>
          <linearGradient id="lake" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0" stop-color="#f2a66e" />
            <stop offset="0.5" stop-color="#7d5a8c" />
            <stop offset="1" stop-color="#1f2a4a" />
          </linearGradient>
        </defs>
        <rect width="1000" height="400" fill="url(#sky)" />
        <circle cx="660" cy="318" r="190" fill="url(#halo)" />
        <circle cx="660" cy="318" r="62" fill="url(#sun)" />
        <polygon fill="#7a5f9e" points="0,322 110,262 210,300 340,214 460,292 560,246 690,306 820,226 930,280 1000,262 1000,500 0,500" />
        <polygon fill="#3f5f86" points="0,352 140,300 270,346 420,282 560,352 700,312 860,362 1000,316 1000,500 0,500" />
        <rect y="378" width="1000" height="122" fill="url(#lake)" />
        <ellipse cx="660" cy="392" rx="120" ry="6" fill="#fff1c4" opacity="0.75" />
        <ellipse cx="660" cy="410" rx="76" ry="4" fill="#ffe3a0" opacity="0.5" />
        <ellipse cx="660" cy="426" rx="40" ry="3" fill="#ffd27a" opacity="0.35" />
        <polygon fill="#16352f" points="0,430 160,398 330,440 470,412 640,452 820,414 1000,446 1000,500 0,500" />
        <polygon fill="#0d211d" points="0,470 90,440 140,466 220,432 300,470 1000,476 1000,500 0,500" />
      </svg>
      <span class="pill tl"><span class="live"></span>Live preview</span>
      <span class="pill tr mono">
        {#if app.monitor}{app.monitor.name} · {app.monitor.width}×{app.monitor.height}{:else}Primary display{/if}
      </span>
      <div class="tray">
        <div class="swatches">
          {#each SWATCHES as c}<span class="sw" style="background: {c}"></span>{/each}
        </div>
        <div class="ramp"></div>
      </div>
    </section>

    <div class="dials">
      <Dial label="Gamma" bind:value={app.dials.gamma} min={0.3} max={2.8} step={0.01} format={(v) => v.toFixed(2)} range={["0.30", "2.80"]} disabled={app.readOnly} onchange={() => app.liveApply()} />
      <Dial
        label="Brightness"
        bind:value={app.dials.brightness}
        min={-0.5}
        max={0.5}
        step={0.01}
        format={(v) => (v > 0 ? "+" : v < 0 ? "−" : "") + Math.abs(v).toFixed(2)}
        range={["−0.50", "+0.50"]}
        tone="light"
        disabled={app.readOnly}
        onchange={() => app.liveApply()}
      />
      <Dial label="Contrast" bind:value={app.dials.contrast} min={0.5} max={2} step={0.01} format={(v) => v.toFixed(2)} range={["0.50", "2.00"]} disabled={app.readOnly} onchange={() => app.liveApply()} />
      <Dial
        label="Vibrance"
        tag={app.vendor === "amd" ? "ADL" : app.vendor === "nvidia" ? "NVAPI" : "N/A"}
        value={app.vibranceShown}
        min={app.vibranceMin}
        max={app.vibranceMax}
        step={1}
        format={(v) => String(Math.round(v))}
        suffix={`/${app.vibranceMax}`}
        range={[String(app.vibranceMin), String(app.vibranceMax)]}
        tone="vivid"
        disabled={app.readOnly}
        unavailable={!app.vendor}
        footnote="Needs an NVIDIA or AMD driver. Gamma, brightness and contrast still work."
        onchange={(v) => {
          app.vibrance = v;
          app.liveApply();
        }}
      />
    </div>

    <div class="footer">
      <span class="chip" class:lossy={app.shades < 256} title={shadesTip}>
        <Layers size={14} />
        <span class="mono">{app.shades}/256</span><span class="wide">shades</span>
        {#if app.shades < 256}<span class="note">· {app.dither ? "dithered" : "banding possible"}</span>{/if}
      </span>
      {#if !app.readOnly}
        {#if app.current?.exe}
          <span class="chip bound" title="Auto-applies while this program runs">
            <Link2 size={14} />
            <span class="mono exe">{app.current.exe}</span>
            <button class="x" title="Unbind" aria-label="Unbind" onclick={() => void app.bindPreset(app.active, null)}><X size={13} /></button>
          </span>
        {:else}
          <button class="chip action" onclick={() => (app.picker = "bind")}><Link2 size={14} /> Bind to a game</button>
        {/if}
      {/if}
      <span class="grow"></span>
      {#if !app.readOnly}
        <button class="btn ghost" disabled={!app.dirty} onclick={() => app.revert()}>Revert</button>
        <button class="btn primary save" disabled={!app.dirty} onclick={() => void app.save()}>
          {#if app.dirty}Save changes{:else}<Check size={15} /> Saved{/if}
        </button>
      {/if}
    </div>
  </div>
</div>

<style>
  /* ── header ── */
  .name-row {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
  }
  .swatch {
    width: 12px;
    height: 12px;
    flex: 0 0 12px;
    border-radius: 50%;
    background: var(--tint);
    box-shadow:
      0 0 0 4px color-mix(in oklab, var(--tint) 20%, transparent),
      0 0 16px color-mix(in oklab, var(--tint) 60%, transparent);
  }
  .title {
    margin: 0;
    min-width: 0;
    font-size: 21px;
    font-weight: 650;
    letter-spacing: -0.015em;
    line-height: 1.2;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .badge {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    flex-shrink: 0;
    height: 22px;
    padding: 0 8px;
    border-radius: 99px;
    background: oklch(1 0 0 / 0.06);
    border: 1px solid var(--line);
    font-size: 11.5px;
    color: var(--fg-muted);
  }
  .badge.unsaved {
    color: var(--accent);
    background: var(--accent-soft);
    border-color: color-mix(in oklab, var(--accent) 30%, transparent);
    animation: fade 160ms var(--ease);
  }
  .sub {
    margin: 0;
    font-size: 12.5px;
    color: var(--fg-muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  /* ── layout ── */
  .wrap {
    flex: 1;
    min-height: 0;
    display: flex;
    container: color / inline-size;
  }
  .content {
    flex: 1;
    min-width: 0;
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    grid-template-rows: minmax(140px, 1fr) auto auto;
    grid-template-areas: "preview" "dials" "footer";
    gap: 12px;
    padding: 2px 24px 20px;
  }
  .dials {
    grid-area: dials;
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 10px;
  }
  @container color (min-width: 960px) {
    .content {
      grid-template-columns: minmax(0, 1fr) 320px;
      grid-template-rows: minmax(0, 1fr) auto;
      grid-template-areas: "preview dials" "footer footer";
    }
    .dials {
      grid-template-columns: 1fr;
      align-content: start;
    }
  }

  /* ── preview ── */
  .preview {
    grid-area: preview;
    position: relative;
    min-height: 0;
    border-radius: var(--r-lg);
    overflow: hidden;
    background: #000;
    border: 1px solid var(--line-2);
    box-shadow:
      0 24px 60px -28px color-mix(in oklab, var(--tint) 70%, transparent),
      var(--shadow);
    transition: box-shadow 400ms var(--ease);
    container: preview / size;
  }
  @container preview (max-height: 260px) {
    .tray {
      left: 10px;
      right: 10px;
      bottom: 10px;
      padding: 7px;
      gap: 6px;
    }
    .sw {
      height: 18px;
      border-radius: 4px;
    }
    .ramp {
      height: 7px;
    }
  }
  .scene {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    filter: brightness(calc(1 + var(--b))) contrast(var(--c)) saturate(max(0, calc(1 + var(--v) * 1.6)));
  }
  .pill {
    position: absolute;
    top: 12px;
    display: inline-flex;
    align-items: center;
    gap: 7px;
    height: 26px;
    padding: 0 10px;
    border-radius: 99px;
    background: oklch(0.15 0.004 60 / 0.55);
    backdrop-filter: blur(10px);
    border: 1px solid oklch(1 0 0 / 0.12);
    font-size: 11.5px;
    color: oklch(1 0 0 / 0.9);
    pointer-events: none;
  }
  .pill.tl {
    left: 12px;
  }
  .pill.tr {
    right: 12px;
    font-size: 11px;
  }
  .live {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--ok);
    color: var(--ok);
    animation: pulse 2s var(--ease) infinite;
  }
  .tray {
    position: absolute;
    left: 12px;
    right: 12px;
    bottom: 12px;
    padding: 10px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    border-radius: var(--r);
    background: oklch(0.12 0.004 60 / 0.5);
    backdrop-filter: blur(14px);
    border: 1px solid oklch(1 0 0 / 0.1);
  }
  .swatches {
    display: flex;
    gap: 6px;
    filter: brightness(calc(1 + var(--b))) contrast(var(--c)) saturate(max(0, calc(1 + var(--v) * 1.6)));
  }
  .sw {
    flex: 1;
    height: 30px;
    border-radius: 6px;
    box-shadow: inset 0 1px 0 oklch(1 0 0 / 0.25);
  }
  .ramp {
    height: 10px;
    border-radius: 99px;
    background: linear-gradient(90deg, #000, #fff);
    filter: brightness(calc(1 + var(--b))) contrast(var(--c));
  }

  /* ── footer ── */
  .footer {
    grid-area: footer;
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    height: 32px;
    padding: 0 12px;
    min-width: 0;
    border-radius: 99px;
    border: 1px solid var(--line);
    background: oklch(1 0 0 / 0.035);
    font-size: 12.5px;
    color: var(--fg-muted);
    white-space: nowrap;
  }
  .chip .mono {
    color: var(--fg-2);
  }
  .chip.lossy {
    color: var(--accent);
    border-color: color-mix(in oklab, var(--accent) 30%, transparent);
    background: var(--accent-soft);
  }
  .chip.lossy .mono {
    color: var(--accent);
  }
  .note {
    color: inherit;
    opacity: 0.85;
  }
  .chip.bound {
    padding-right: 4px;
    color: var(--ok);
    border-color: color-mix(in oklab, var(--ok) 25%, transparent);
    background: var(--ok-soft);
  }
  .exe {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .chip.bound .exe {
    color: var(--fg);
  }
  .x {
    width: 24px;
    height: 24px;
    display: grid;
    place-items: center;
    border: 0;
    border-radius: 50%;
    background: transparent;
    color: var(--fg-muted);
  }
  .x:hover {
    background: oklch(1 0 0 / 0.1);
    color: var(--fg);
  }
  .chip.action {
    border-style: dashed;
    border-color: var(--line-3);
    color: var(--fg-2);
    transition:
      border-color 140ms var(--ease),
      color 140ms var(--ease),
      background 140ms var(--ease);
  }
  .chip.action:hover {
    border-color: color-mix(in oklab, var(--accent) 60%, transparent);
    background: var(--accent-soft);
    color: var(--fg);
  }
  .grow {
    flex: 1;
  }
  .save {
    min-width: 112px;
  }
  .chip,
  .footer .btn {
    flex-shrink: 0;
  }
  /* Minimum window (720 wide): drop the word "shades" so the footer fits. */
  @container color (max-width: 520px) {
    .wide {
      display: none;
    }
  }
  .save:disabled {
    opacity: 1;
    background: oklch(1 0 0 / 0.04);
    border-color: var(--line);
    color: var(--fg-faint);
    box-shadow: none;
    font-weight: 500;
  }
</style>
