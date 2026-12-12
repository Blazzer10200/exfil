<script lang="ts">
  // Styled replacement for the OS-native tray menu. Rendered in its own
  // frameless transparent always-on-top window ("tray"); the backend shows it
  // at the cursor on tray-icon click and hides it on focus loss.
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { getCurrentWindow, LogicalSize } from "@tauri-apps/api/window";
  import { getVersion } from "@tauri-apps/api/app";
  import { AppWindow, RotateCcw, Power } from "lucide-svelte";
  import { getPresets } from "$lib/api";

  const MARGIN = 12; // transparent gutter so the CSS shadow has room to render
  const win = getCurrentWindow();

  let menuEl: HTMLElement | undefined = $state();
  let version = $state("");
  let openSeq = $state(0); // bumped per open so the entrance animation replays
  let preset = $state("—");

  function act(action: "show" | "reset" | "quit") {
    invoke("tray_action", { action }).catch(() => win.hide());
  }

  async function refresh() {
    try {
      const p = await getPresets();
      preset = p.presets.find((x) => x.slot === p.active)?.name ?? "Normal";
    } catch {
      // the menu still works without the readout
    }
  }

  function autofocus(node: HTMLElement) {
    node.focus();
  }

  function onMenuKey(e: KeyboardEvent) {
    if (e.key !== "ArrowDown" && e.key !== "ArrowUp") return;
    e.preventDefault();
    const items = [...(menuEl?.querySelectorAll<HTMLButtonElement>(".item") ?? [])];
    if (!items.length) return;
    const i = items.indexOf(document.activeElement as HTMLButtonElement);
    const next = e.key === "ArrowDown" ? (i + 1) % items.length : (i - 1 + items.length) % items.length;
    items[next].focus();
  }

  onMount(() => {
    getVersion().then((v) => (version = v));
    refresh();
    // Fit the transparent window exactly around the rendered menu.
    if (menuEl) {
      const r = menuEl.getBoundingClientRect();
      win.setSize(new LogicalSize(Math.ceil(r.width) + MARGIN * 2, Math.ceil(r.height) + MARGIN * 2));
    }
    const unlisten = win.listen("tray-open", () => {
      openSeq += 1;
      refresh();
    });
    return () => {
      unlisten.then((u) => u());
    };
  });
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && win.hide()} />

<button class="bd" aria-label="Close menu" onclick={() => win.hide()}></button>

{#key openSeq}
  <div class="tray" role="menu" aria-label="EXFIL tray menu" tabindex="-1" use:autofocus bind:this={menuEl} onkeydown={onMenuKey}>
    <div class="brand">
      <img class="logo" src="/favicon.png" alt="" draggable="false" />
      <span class="name">EXFIL</span>
      {#if version}<span class="ver mono">v{version}</span>{/if}
    </div>
    <div class="active">
      <span class="k">Active preset</span>
      <span class="v">{preset}</span>
    </div>
    <button class="item" role="menuitem" onclick={() => act("show")}><AppWindow size={15} /> Show EXFIL</button>
    <button class="item" role="menuitem" onclick={() => act("reset")}><RotateCcw size={15} /> Reset display</button>
    <div class="sep"></div>
    <button class="item danger" role="menuitem" onclick={() => act("quit")}><Power size={15} /> Quit</button>
  </div>
{/key}

<style>
  :global(html),
  :global(body) {
    background: transparent !important;
  }
  .bd {
    position: fixed;
    inset: 0;
    background: transparent;
    border: none;
    padding: 0;
    cursor: default;
  }
  .tray {
    position: fixed;
    top: 12px;
    left: 12px;
    width: 210px;
    padding: 6px;
    display: flex;
    flex-direction: column;
    gap: 1px;
    background: var(--elevated);
    border: 1px solid var(--line-2);
    border-radius: 12px;
    box-shadow: var(--highlight), 0 14px 34px oklch(0 0 0 / 0.55);
    animation: tray-in 140ms var(--ease);
    transform-origin: bottom left;
    outline: none;
  }
  @keyframes tray-in {
    from { opacity: 0; transform: scale(0.97) translateY(4px); }
    to { opacity: 1; transform: none; }
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 8px 4px;
  }
  .logo {
    width: 18px;
    height: 18px;
    border-radius: 5px;
    -webkit-user-drag: none;
  }
  .name {
    font-size: 13px;
    font-weight: 650;
    letter-spacing: 0.05em;
    color: var(--fg);
  }
  .ver {
    margin-left: auto;
    font-size: 11px;
    color: var(--fg-faint);
  }
  .active {
    display: flex;
    flex-direction: column;
    gap: 1px;
    margin: 4px 2px 6px;
    padding: 7px 8px;
    border-radius: 8px;
    background: oklch(1 0 0 / 0.04);
    font-size: 11.5px;
  }
  .active .k {
    color: var(--fg-faint);
  }
  .active .v {
    font-size: 13px;
    font-weight: 500;
    color: var(--accent);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .item {
    display: flex;
    align-items: center;
    gap: 9px;
    height: 32px;
    padding: 0 9px;
    border: 0;
    border-radius: 7px;
    background: transparent;
    font-size: 13px;
    color: var(--fg-2);
    text-align: left;
    cursor: pointer;
  }
  .item :global(svg) {
    color: var(--fg-muted);
  }
  .item:hover,
  .item:focus-visible {
    background: oklch(1 0 0 / 0.07);
    color: var(--fg);
    outline: none;
  }
  .item.danger,
  .item.danger :global(svg) {
    color: var(--danger);
  }
  .item.danger:hover,
  .item.danger:focus-visible {
    background: var(--danger-soft);
  }
  .sep {
    height: 1px;
    margin: 3px 6px;
    background: var(--line);
  }
</style>
