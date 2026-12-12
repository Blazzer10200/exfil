<script lang="ts">
  // Live tuning of one monitor's own picture settings over DDC/CI
  // (brightness, contrast, RGB gain), shown under its row in Settings →
  // Monitors. Writes go straight to the monitor and stay there; Undo puts
  // back the values read when the panel opened.
  import { onMount } from "svelte";
  import Slider from "./Slider.svelte";
  import { getMonitorControls, getWhiteBalance, setMonitorControl, setWhiteBalance, type MonitorControl, type MonitorControlName } from "./api";
  import { toast, reason } from "./toast.svelte";

  let { gdi, id, hdr }: { gdi: string; id: string; hdr: boolean } = $props();

  // GPU white balance for this monitor only, in percent (100 = unchanged).
  let wb = $state<[number, number, number]>([100, 100, 100]);
  let wbBusy = false;
  let wbNext = false;
  let wbTouched = false; // a drag before the saved values load wins
  onMount(() => {
    getWhiteBalance(id)
      .then((m) => {
        if (!wbTouched) wb = m.map((k) => Math.round(k * 100)) as [number, number, number];
      })
      .catch((e) => toast.error(`Couldn't read the color fix: ${reason(e)}`));
  });
  async function sendWb() {
    wbTouched = true;
    wbNext = true;
    if (wbBusy) return;
    wbBusy = true;
    try {
      while (wbNext) {
        wbNext = false;
        await setWhiteBalance(id, wb[0] / 100, wb[1] / 100, wb[2] / 100);
      }
    } catch (e) {
      toast.error(`Couldn't change the color: ${reason(e)}`);
    } finally {
      wbBusy = false;
    }
  }
  function resetWb() {
    wb = [100, 100, 100];
    void sendWb();
  }
  const WB: [string, string][] = [
    ["Red", "oklch(0.68 0.2 25)"],
    ["Green", "oklch(0.75 0.18 145)"],
    ["Blue", "oklch(0.66 0.18 255)"],
  ];

  const LABELS: Record<MonitorControlName, string> = {
    brightness: "Brightness",
    contrast: "Contrast",
    red: "Red",
    green: "Green",
    blue: "Blue",
  };
  const TONE: Record<MonitorControlName, string> = {
    brightness: "",
    contrast: "",
    red: "oklch(0.68 0.2 25)",
    green: "oklch(0.75 0.18 145)",
    blue: "oklch(0.66 0.18 255)",
  };

  let controls = $state<MonitorControl[]>([]);
  let original: MonitorControl[] = [];
  let error = $state("");
  let loading = $state(true);

  onMount(async () => {
    try {
      controls = await getMonitorControls(gdi);
      original = controls.map((c) => ({ ...c }));
    } catch (e) {
      error = reason(e);
    } finally {
      loading = false;
    }
  });

  // DDC/CI is slow: one write in flight per control, and only the latest
  // value is sent once it lands.
  const busy = new Set<MonitorControlName>();
  const next = new Map<MonitorControlName, number>();
  async function send(name: MonitorControlName, value: number) {
    next.set(name, value);
    if (busy.has(name)) return;
    busy.add(name);
    try {
      while (next.has(name)) {
        const v = next.get(name)!;
        next.delete(name);
        await setMonitorControl(gdi, name, v);
      }
    } catch (e) {
      next.delete(name);
      toast.error(`Couldn't change ${LABELS[name].toLowerCase()}: ${reason(e)}`);
      // Show what the monitor really has, not where the slider was dragged.
      controls = await getMonitorControls(gdi).catch(() => controls);
    } finally {
      busy.delete(name);
    }
  }

  async function undo() {
    for (const o of original) {
      const c = controls.find((x) => x.name === o.name);
      if (c && c.value !== o.value) {
        c.value = o.value;
        await send(o.name, o.value);
      }
    }
  }
  const changed = $derived(controls.some((c) => original.find((o) => o.name === c.name)?.value !== c.value));
</script>

<div class="tune">
  <span class="head">Color fix · this monitor only</span>
  {#each WB as [label, tone], i}
    <div class="ctl" style="--tone: {tone}">
      <span class="name tinted">{label}</span>
      <span class="track"><Slider bind:value={wb[i]} min={50} max={100} step={1} {label} disabled={hdr} onchange={() => sendWb()} /></span>
      <span class="num mono">{wb[i]}%</span>
    </div>
  {/each}
  <div class="foot">
    <span class="note" class:err={hdr}>
      {hdr
        ? "Paused while HDR is on: in HDR the monitor sets its own white. Turn HDR off to use this."
        : "Done on the graphics card, whatever mode the monitor is in (not in HDR). Too yellow: lower Red and Green. Too blue: lower Blue."}
    </span>
    <button class="btn sm" disabled={hdr || wb.every((v) => v === 100)} onclick={resetWb}>Reset</button>
  </div>

  <span class="head">Monitor's own settings</span>
  {#if loading}
    <span class="note">Reading the monitor…</span>
  {:else if error}
    <span class="note err">{error}</span>
  {:else}
    {#each controls as c (c.name)}
      <div class="ctl" style={TONE[c.name] ? `--tone: ${TONE[c.name]}` : ""}>
        <span class="name" class:tinted={!!TONE[c.name]}>{LABELS[c.name]}</span>
        <span class="track"><Slider bind:value={c.value} min={0} max={c.max} step={1} label={LABELS[c.name]} onchange={(v) => send(c.name, v)} /></span>
        <span class="num mono">{c.value}</span>
      </div>
    {/each}
    <div class="foot">
      <span class="note">Saved in the monitor itself, like its own menu. Some menu modes lock these (HDR Mode, sRGB, game modes); the colour ones only work in the monitor's User colour mode. Use Color fix above for colour.</span>
      <button class="btn sm" disabled={!changed} onclick={undo}>Undo</button>
    </div>
  {/if}
</div>

<style>
  .tune {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 4px 16px 14px;
  }
  .head {
    margin-top: 6px;
    font-size: 11px;
    letter-spacing: 0.04em;
    text-transform: uppercase;
    color: var(--fg-faint);
  }
  .ctl {
    display: grid;
    grid-template-columns: 84px 1fr 34px;
    align-items: center;
    gap: 12px;
  }
  .name {
    font-size: 12.5px;
    color: var(--fg-2);
  }
  .name.tinted {
    color: var(--tone);
  }
  .num {
    font-size: 12.5px;
    text-align: right;
    color: var(--fg);
  }
  .foot {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-top: 4px;
  }
  .note {
    flex: 1;
    font-size: 11.5px;
    color: var(--fg-muted);
  }
  .note.err {
    color: var(--danger);
  }
</style>
