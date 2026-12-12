<script lang="ts">
  // Color-view dial card: label + tag, large readout, slider, range ends.
  import Slider from "./Slider.svelte";

  interface Props {
    label: string;
    tag?: string; // small pill after the label (e.g. "NVAPI")
    value: number;
    min: number;
    max: number;
    step: number;
    format: (v: number) => string;
    range: [string, string];
    suffix?: string; // e.g. "/100" rendered small after the value
    tone?: "accent" | "light" | "vivid";
    disabled?: boolean;
    unavailable?: boolean; // vendor missing → dimmed, dash readout, footnote
    footnote?: string;
    onchange?: (v: number) => void;
  }
  let {
    label,
    tag,
    value = $bindable(),
    min,
    max,
    step,
    format,
    range,
    suffix,
    tone = "accent",
    disabled = false,
    unavailable = false,
    footnote,
    onchange,
  }: Props = $props();
</script>

<div class="dial card" class:off={disabled} class:na={unavailable}>
  <div class="head">
    <span class="label">{label}</span>
    {#if tag}<span class="tag mono">{tag}</span>{/if}
    <span class="value mono">
      {#if unavailable}—{:else}{format(value)}{#if suffix}<span class="suffix">{suffix}</span>{/if}{/if}
    </span>
  </div>
  <Slider bind:value {min} {max} {step} {label} {tone} disabled={disabled || unavailable} {onchange} />
  {#if unavailable && footnote}
    <div class="foot">{footnote}</div>
  {:else}
    <div class="range mono">
      <span>{range[0]}</span>
      <span>{range[1]}</span>
    </div>
  {/if}
</div>

<style>
  .dial {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 12px 14px 10px;
    border-radius: var(--r);
    transition:
      opacity 160ms var(--ease),
      border-color 160ms var(--ease);
  }
  .dial:hover:not(.off):not(.na) {
    border-color: var(--line-2);
  }
  .dial.off .head,
  .dial.off .range {
    opacity: 0.55;
  }
  .dial.na {
    opacity: 0.55;
  }
  .head {
    display: flex;
    align-items: center;
    gap: 7px;
  }
  .label {
    font-size: 12.5px;
    font-weight: 500;
    color: var(--fg-2);
  }
  .tag {
    padding: 1px 6px;
    border-radius: 99px;
    background: oklch(1 0 0 / 0.06);
    font-size: 10px;
    color: var(--fg-faint);
  }
  .value {
    margin-left: auto;
    font-size: 19px;
    font-weight: 500;
    line-height: 1;
    letter-spacing: -0.02em;
    color: var(--fg);
  }
  .suffix {
    margin-left: 1px;
    font-size: 11px;
    color: var(--fg-faint);
  }
  .range {
    display: flex;
    justify-content: space-between;
    font-size: 10.5px;
    color: var(--fg-faint);
  }
  .foot {
    font-size: 11px;
    color: var(--fg-muted);
    line-height: 1.35;
  }
</style>
