<script lang="ts">
  // Inline rename in the page header: title-sized input, n / max counter,
  // Save / Cancel. Enter saves, Escape cancels, blur cancels.
  interface Props {
    value: string;
    onsave: (name: string) => void;
    oncancel: () => void;
  }
  let { value, onsave, oncancel }: Props = $props();
  const max = 24;
  // svelte-ignore state_referenced_locally
  let draft = $state(value);
  const clean = $derived(draft.trim().slice(0, max));

  function save() {
    if (!clean || clean === value) return oncancel();
    onsave(clean);
  }
  function onkeydown(e: KeyboardEvent) {
    if (e.key === "Enter") {
      e.preventDefault();
      save();
    } else if (e.key === "Escape") {
      e.preventDefault();
      oncancel();
    }
  }
  function focus(node: HTMLInputElement) {
    node.focus();
    node.select();
  }
  // Blur cancels unless focus moved to one of our buttons.
  let root = $state<HTMLElement>();
  function onfocusout(e: FocusEvent) {
    if (root && e.relatedTarget instanceof Node && root.contains(e.relatedTarget)) return;
    oncancel();
  }
</script>

<div class="rename" bind:this={root} {onfocusout}>
  <input class="field name" bind:value={draft} maxlength={max} spellcheck="false" aria-label="Preset name" use:focus {onkeydown} />
  <span class="count mono">{draft.length}/{max}</span>
  <button class="btn primary sm" onmousedown={(e) => e.preventDefault()} onclick={save}>Save</button>
  <button class="btn ghost sm" onmousedown={(e) => e.preventDefault()} onclick={oncancel}>Cancel</button>
</div>

<style>
  .rename {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }
  .name {
    height: 30px;
    margin: -3px 0 -2px;
    width: 260px;
    min-width: 0;
    font-size: 17px;
    font-weight: 600;
    letter-spacing: -0.01em;
    border-color: color-mix(in oklab, var(--accent) 70%, transparent);
    box-shadow: 0 0 0 3px color-mix(in oklab, var(--accent) 18%, transparent);
  }
  .count {
    font-size: 11px;
    color: var(--fg-faint);
    white-space: nowrap;
  }
</style>
