<script lang="ts">
  // Bare range track (no label/readout — Dial wraps it).
  // The thumb tracks the pointer continuously (input step="any") while the
  // VALUE snaps to `step`; on release / external change the thumb eases onto
  // the snapped value, so coarse integer ranges still feel fluid.
  import { untrack } from "svelte";

  interface Props {
    value: number;
    min: number;
    max: number;
    step: number;
    label: string; // aria only
    disabled?: boolean;
    tone?: "accent" | "light" | "vivid";
    onchange?: (v: number) => void;
  }
  let { value = $bindable(), min, max, step, label, disabled = false, tone = "accent", onchange }: Props = $props();

  // Visual thumb position — NaN until the first sync (no glide on mount).
  let pos = $state(NaN);
  let dragging = false;
  let raf = 0;

  const shown = $derived(Number.isNaN(pos) ? value : pos);
  const pct = $derived(Math.min(100, Math.max(0, ((shown - min) / (max - min)) * 100)));

  function quantize(v: number) {
    const decimals = (String(step).split(".")[1] ?? "").length;
    const q = Math.round((v - min) / step) * step + min;
    return Number(Math.min(max, Math.max(min, q)).toFixed(decimals));
  }

  function commit(v: number) {
    const q = quantize(v);
    if (q !== value) {
      value = q;
      onchange?.(q);
    }
  }

  function glideTo(target: number) {
    cancelAnimationFrame(raf);
    const from = untrack(() => pos);
    if (Number.isNaN(from) || from === target) {
      pos = target;
      return;
    }
    const t0 = performance.now();
    const tick = (now: number) => {
      const k = Math.min(1, (now - t0) / 140);
      pos = from + (target - from) * (1 - (1 - k) ** 3);
      if (k < 1) raf = requestAnimationFrame(tick);
    };
    raf = requestAnimationFrame(tick);
  }

  // External value changes (preset switch, re-center) glide the thumb too.
  $effect(() => {
    const v = value;
    if (!dragging) glideTo(v);
  });
  $effect(() => () => cancelAnimationFrame(raf));

  function oninput(e: Event) {
    dragging = true;
    cancelAnimationFrame(raf);
    pos = parseFloat((e.target as HTMLInputElement).value);
    commit(pos);
  }

  function release() {
    if (!dragging) return;
    dragging = false;
    glideTo(value);
  }

  // step="any" leaves keyboard steps to the browser — do them explicitly.
  function onkeydown(e: KeyboardEvent) {
    const big = Math.max(step, (max - min) / 10);
    const delta: Record<string, number> = {
      ArrowRight: step,
      ArrowUp: step,
      ArrowLeft: -step,
      ArrowDown: -step,
      PageUp: big,
      PageDown: -big,
    };
    let next: number | undefined;
    if (e.key in delta) next = value + delta[e.key];
    else if (e.key === "Home") next = min;
    else if (e.key === "End") next = max;
    if (next === undefined) return;
    e.preventDefault();
    commit(next);
  }
</script>

<input
  type="range"
  class="track {tone}"
  aria-label={label}
  {min}
  {max}
  step="any"
  value={shown}
  {disabled}
  {oninput}
  onchange={release}
  onpointerup={release}
  {onkeydown}
  style="--pct: {pct}%"
/>

<style>
  /* Rounded 6px track; the fill is a separate layer sized to --pct so it can
     carry a gradient (per tone) without stretching it. */
  .track {
    -webkit-appearance: none;
    appearance: none;
    display: block;
    width: 100%;
    height: 20px;
    margin: 0;
    background: transparent;
    --fill: var(--accent-grad);
    --knob: var(--accent);
    outline: none;
    cursor: pointer;
    touch-action: none;
  }
  .track.light {
    --fill: linear-gradient(90deg, oklch(0.45 0.005 60), oklch(0.97 0.005 60));
    --knob: oklch(0.9 0.005 60);
  }
  .track.vivid {
    --fill: linear-gradient(90deg, oklch(0.6 0.03 300), oklch(0.68 0.2 330), oklch(0.75 0.16 230), oklch(0.82 0.17 150));
    --knob: oklch(0.75 0.16 230);
  }
  .track:disabled {
    cursor: default;
  }
  .track::-webkit-slider-runnable-track {
    height: 6px;
    border-radius: 99px;
    background:
      var(--fill) 0 0 / var(--pct) 100% no-repeat,
      oklch(1 0 0 / 0.09);
    box-shadow: inset 0 1px 1px oklch(0 0 0 / 0.35);
  }
  .track:disabled::-webkit-slider-runnable-track {
    background:
      linear-gradient(oklch(1 0 0 / 0.16), oklch(1 0 0 / 0.16)) 0 0 / var(--pct) 100% no-repeat,
      oklch(1 0 0 / 0.07);
  }
  .track::-webkit-slider-thumb {
    -webkit-appearance: none;
    appearance: none;
    width: 16px;
    height: 16px;
    margin-top: -5px;
    border: 0;
    border-radius: 50%;
    background: white;
    box-shadow:
      0 0 0 3px color-mix(in oklab, var(--knob) 85%, transparent),
      0 2px 6px oklch(0 0 0 / 0.5);
    transition:
      transform 140ms var(--ease),
      box-shadow 140ms var(--ease);
  }
  .track:hover:not(:disabled)::-webkit-slider-thumb {
    transform: scale(1.1);
  }
  .track:active:not(:disabled)::-webkit-slider-thumb {
    transform: scale(1.15);
    box-shadow:
      0 0 0 3px var(--knob),
      0 0 0 8px color-mix(in oklab, var(--knob) 22%, transparent),
      0 2px 6px oklch(0 0 0 / 0.5);
  }
  .track:focus-visible::-webkit-slider-thumb {
    box-shadow:
      0 0 0 3px var(--knob),
      0 0 0 7px color-mix(in oklab, var(--knob) 35%, transparent);
  }
  .track:disabled::-webkit-slider-thumb {
    background: oklch(0.55 0.005 60);
    box-shadow: 0 1px 3px oklch(0 0 0 / 0.4);
  }
</style>
