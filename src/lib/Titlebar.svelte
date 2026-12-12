<script lang="ts">
  // Page header + window drag bar: title / subtitle (or a custom `heading`
  // snippet), view actions, then minimize / close in the top-right corner.
  // Close hides to tray: the backend's CloseRequested handler owns that.
  import type { Snippet } from "svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { Minus, X } from "lucide-svelte";

  interface Props {
    title?: string;
    sub?: string;
    heading?: Snippet;
    actions?: Snippet;
  }
  let { title = "", sub = "", heading, actions }: Props = $props();

  const win = getCurrentWindow();
</script>

<header class="titlebar" data-tauri-drag-region>
  <div class="head" data-tauri-drag-region>
    {#if heading}
      {@render heading()}
    {:else}
      <h1 class="title" data-tauri-drag-region>{title}</h1>
      {#if sub}<p class="sub" data-tauri-drag-region>{sub}</p>{/if}
    {/if}
  </div>
  {#if actions}
    <div class="actions">{@render actions()}</div>
  {/if}
  <div class="wc-group">
    <button class="wc" aria-label="Minimize" title="Minimize" onclick={() => win.minimize()}>
      <Minus size={15} />
    </button>
    <button class="wc close" aria-label="Close" title="Hide to tray" onclick={() => win.hide()}>
      <X size={15} />
    </button>
  </div>
</header>

<style>
  .titlebar {
    position: relative;
    flex: 0 0 auto;
    min-height: 76px;
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 14px 104px 10px 24px;
  }
  .head {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .title {
    margin: 0;
    font-size: 21px;
    font-weight: 650;
    letter-spacing: -0.015em;
    line-height: 1.2;
    color: var(--fg);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .sub {
    margin: 0;
    font-size: 12.5px;
    color: var(--fg-muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .actions {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .wc-group {
    position: absolute;
    top: 0;
    right: 0;
    display: flex;
  }
  .wc {
    width: 46px;
    height: 34px;
    display: grid;
    place-items: center;
    border: 0;
    background: transparent;
    color: var(--fg-muted);
    transition:
      background 120ms var(--ease),
      color 120ms var(--ease);
  }
  .wc:hover {
    background: oklch(1 0 0 / 0.07);
    color: var(--fg);
  }
  .wc.close:hover {
    background: oklch(0.6 0.21 25);
    color: #fff;
  }
</style>
