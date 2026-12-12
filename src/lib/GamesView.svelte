<script lang="ts">
  // GAMES: one card row per bound program and the preset it switches in,
  // with Desktop as the locked fallback row on top.
  import { Monitor, ShieldCheck, Plus, Pencil, Lock, Gamepad2, ChevronDown } from "lucide-svelte";
  import { app, type Binding } from "./state.svelte";
  import Titlebar from "./Titlebar.svelte";
  import ArmChip from "./ArmChip.svelte";

  const userPresets = $derived(app.presets.filter((p) => p.slot !== "Normal"));

  const title = (exe: string) => {
    const base = exe.replace(/\.exe$/i, "");
    return base.charAt(0).toUpperCase() + base.slice(1);
  };
  const mono = (exe: string) => exe.replace(/[^a-z0-9]/gi, "").slice(0, 2).toUpperCase() || "?";

  // Moving a program to another preset is one backend call: binding an exe
  // to a slot clears it from whichever slot held it before.
  // If it fails, put the dropdown back on the preset that is still bound.
  async function setPreset(b: Binding, select: HTMLSelectElement) {
    if (!(await app.bindPreset(select.value, b.exe))) select.value = b.preset.slot;
  }
  const unbind = (b: Binding) => app.bindPreset(b.preset.slot, null);
  async function edit(b: Binding) {
    await app.pickPreset(b.preset.slot);
    app.setView("color");
  }
</script>

<Titlebar title="Games" sub="Each game switches in its own preset while it runs, then hands back">
  {#snippet actions()}
    <button class="btn primary sm" onclick={() => (app.picker = "create")}><Plus size={15} /> Bind a game</button>
  {/snippet}
</Titlebar>

<div class="body">
  {#if app.bindings.length}
    <div class="list card">
      <div class="row desktop">
        <span class="avatar"><Monitor size={16} /></span>
        <span class="prog">
          <span class="t">Desktop</span>
          <span class="e">When no bound game is in front</span>
        </span>
        <span class="preset-fixed"><span class="pdot" style="--sw: var(--slot-normal)"></span>Normal <Lock size={12} /></span>
        <span class="status" class:on={!app.inFrontBound}><span class="sdot"></span>{app.inFrontBound ? "Standby" : "Active"}</span>
        <span class="acts"></span>
      </div>
      {#each app.bindings as b, i (b.exe)}
        {@const front = app.inFront === b.exe}
        <div class="row" class:front style="--i: {i}; --ac: {app.accentFor(b.preset.slot)}">
          <span class="avatar tinted mono">{mono(b.exe)}</span>
          <span class="prog">
            <span class="t">{title(b.exe)}</span>
            <span class="e mono">{b.exe}</span>
          </span>
          <label class="select">
            <span class="pdot" style="--sw: var(--ac)"></span>
            <select value={b.preset.slot} aria-label="Preset for {b.exe}" onchange={(e) => void setPreset(b, e.currentTarget)}>
              {#each userPresets as p (p.slot)}<option value={p.slot}>{p.name}</option>{/each}
            </select>
            <ChevronDown size={14} />
          </label>
          <span class="status" class:on={front}><span class="sdot"></span>{front ? "Running" : "Idle"}</span>
          <span class="acts">
            <button class="btn ghost icon sm" title="Edit preset" aria-label="Edit preset" onclick={() => void edit(b)}><Pencil size={15} /></button>
            <ArmChip label="Unbind" confirm="Unbind?" size="sm" icon onconfirm={() => void unbind(b)} />
          </span>
        </div>
      {/each}
    </div>
  {:else}
    <div class="empty card">
      <span class="hero"><Gamepad2 size={26} strokeWidth={1.6} /></span>
      <h2>No games bound yet</h2>
      <p>Start a game, then pick it here. EXFIL makes a preset named after it and switches it in whenever the game runs.</p>
      <span class="eb">
        <button class="btn primary" onclick={() => (app.picker = "create")}><Plus size={15} /> Pick a running game</button>
        <button class="btn" onclick={() => app.setView("color")}>Tune color first</button>
      </span>
    </div>
  {/if}
  <p class="callout">
    <ShieldCheck size={15} />
    <span>Detection is a read-only window and process list. No injection, no hooks: safe with BattlEye and EAC.</span>
  </p>
</div>

<style>
  .body {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 14px;
    padding: 2px 24px 20px;
  }
  .list {
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }
  .row {
    display: grid;
    grid-template-columns: 36px minmax(0, 1.3fr) minmax(130px, 1fr) 84px 68px;
    gap: 14px;
    align-items: center;
    padding: 12px 14px;
    animation: rise 240ms var(--ease) both;
    animation-delay: calc(var(--i, 0) * 35ms);
    transition: background 120ms var(--ease);
  }
  .row + .row {
    border-top: 1px solid var(--line);
  }
  .row:hover {
    background: oklch(1 0 0 / 0.025);
  }
  .row.front {
    background: linear-gradient(90deg, var(--ok-soft), transparent 60%);
  }
  .row.desktop {
    background: oklch(1 0 0 / 0.02);
  }
  .avatar {
    width: 36px;
    height: 36px;
    display: grid;
    place-items: center;
    border-radius: var(--r);
    background: var(--surface-3);
    font-size: 12px;
    font-weight: 600;
    color: var(--fg-muted);
  }
  .avatar.tinted {
    background: color-mix(in oklab, var(--ac) 18%, var(--surface-2));
    border: 1px solid color-mix(in oklab, var(--ac) 40%, transparent);
    color: var(--ac);
    box-shadow: 0 4px 14px -6px color-mix(in oklab, var(--ac) 60%, transparent);
  }
  .prog {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  .t {
    font-size: 13.5px;
    font-weight: 550;
    color: var(--fg);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .e {
    font-size: 11.5px;
    color: var(--fg-faint);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .pdot {
    width: 8px;
    height: 8px;
    flex: 0 0 8px;
    border-radius: 50%;
    background: var(--sw);
  }
  .preset-fixed {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    height: 32px;
    padding: 0 10px;
    color: var(--fg-muted);
  }
  .select {
    position: relative;
    display: flex;
    align-items: center;
    gap: 8px;
    height: 32px;
    padding: 0 10px;
    border-radius: var(--r-sm);
    border: 1px solid var(--line-2);
    background: var(--surface-2);
    color: var(--fg-muted);
    box-shadow: var(--highlight);
    transition: border-color 140ms var(--ease);
  }
  .select:hover {
    border-color: var(--line-3);
  }
  .select:focus-within {
    border-color: color-mix(in oklab, var(--accent) 70%, transparent);
  }
  .select select {
    -webkit-appearance: none;
    appearance: none;
    position: absolute;
    inset: 0;
    width: 100%;
    padding: 0 30px 0 26px;
    border: 0;
    background: transparent;
    color: var(--fg);
    font-size: 13px;
    outline: none;
    cursor: pointer;
  }
  .select :global(svg) {
    margin-left: auto;
    pointer-events: none;
  }
  .select option {
    background: var(--elevated);
    color: var(--fg);
  }
  .status {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    font-size: 12.5px;
    color: var(--fg-faint);
  }
  .status.on {
    color: var(--ok);
  }
  .sdot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: currentColor;
    opacity: 0.6;
  }
  .status.on .sdot {
    opacity: 1;
    animation: pulse 2s var(--ease) infinite;
  }
  .acts {
    display: flex;
    justify-content: flex-end;
    gap: 2px;
  }
  .empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    padding: 40px 24px;
    text-align: center;
  }
  .hero {
    width: 56px;
    height: 56px;
    margin-bottom: 8px;
    display: grid;
    place-items: center;
    border-radius: var(--r-lg);
    background: var(--accent-soft);
    border: 1px solid color-mix(in oklab, var(--accent) 30%, transparent);
    color: var(--accent);
    box-shadow: 0 10px 30px -10px color-mix(in oklab, var(--accent) 60%, transparent);
  }
  .empty h2 {
    margin: 0;
    font-size: 16px;
    font-weight: 600;
  }
  .empty p {
    margin: 0;
    max-width: 400px;
    font-size: 13px;
    color: var(--fg-muted);
  }
  .eb {
    display: flex;
    gap: 8px;
    margin-top: 14px;
  }
  .callout {
    margin: auto 0 0;
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 10px 14px;
    border-radius: var(--r);
    background: color-mix(in oklab, var(--info) 6%, transparent);
    border: 1px solid color-mix(in oklab, var(--info) 18%, transparent);
    font-size: 12px;
    color: var(--fg-muted);
  }
  .callout :global(svg) {
    flex-shrink: 0;
    color: var(--info);
  }
  @media (max-width: 860px) {
    .row {
      grid-template-columns: 36px minmax(0, 1fr) minmax(120px, 1fr) 68px;
    }
    .status {
      display: none;
    }
  }
</style>
