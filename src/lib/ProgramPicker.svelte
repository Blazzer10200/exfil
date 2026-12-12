<script lang="ts">
  // Program picker modal: browse for an .exe, or pick a running window. Hands
  // back the lowercased exe basename + a display title; callers decide what
  // binding means. The list is a read-only window enumeration (no injection).
  import { onMount } from "svelte";
  import { open as openDialog } from "@tauri-apps/plugin-dialog";
  import { FolderOpen, RotateCw, Search, X } from "lucide-svelte";
  import { listWindowPrograms, type WindowProc } from "./api";
  import { app } from "./state.svelte";
  import { toast, reason } from "./toast.svelte";

  interface Props {
    title: string;
    sub: string;
    onpick: (exe: string, title: string) => void;
    onclose: () => void;
    /** Name of whatever this exe is already bound to (shows "→ X · <boundHint>"). */
    boundTo?: (exe: string) => string | null;
    /** What picking an already-bound exe does. */
    boundHint?: string;
  }
  let { title, sub, onpick, onclose, boundTo, boundHint = "will rebind" }: Props = $props();

  let procs = $state<WindowProc[]>([]);
  let filter = $state("");
  let loading = $state(true);

  const filtered = $derived.by(() => {
    const q = filter.trim().toLowerCase();
    const list = q ? procs.filter((p) => p.title.toLowerCase().includes(q) || p.exe.includes(q)) : procs;
    // In-front program first.
    return [...list].sort((a, b) => Number(b.exe === app.inFront) - Number(a.exe === app.inFront));
  });

  async function load() {
    loading = true;
    try {
      procs = await listWindowPrograms();
    } catch (e) {
      procs = [];
      toast.error(`Couldn't list windows: ${reason(e)}`);
    } finally {
      loading = false;
    }
  }
  onMount(load);

  async function browse() {
    const picked = await openDialog({ multiple: false, directory: false, filters: [{ name: "Programs", extensions: ["exe"] }] });
    if (typeof picked !== "string") return;
    const base = picked.split(/[\\/]/).pop()?.toLowerCase() ?? "";
    if (!base) return;
    onpick(base, base.replace(/\.exe$/i, ""));
    onclose();
  }
  function pick(p: WindowProc) {
    onpick(p.exe, p.title);
    onclose();
  }
  function focus(node: HTMLElement) {
    node.focus();
  }
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && onclose()} />

<button class="backdrop" aria-label="Close" onclick={onclose}></button>
<div class="dialog" role="dialog" aria-modal="true" aria-label={title} tabindex="-1" use:focus>
  <button class="close btn ghost icon sm" aria-label="Close" onclick={onclose}><X size={16} /></button>
  <div class="head">
    <h2 class="title">{title}</h2>
    <p class="sub">{sub}</p>
  </div>
  <div class="filter-row">
    <label class="search">
      <Search size={14} />
      <input class="field" placeholder="Search running windows" bind:value={filter} />
    </label>
    <button class="btn icon" title="Refresh" aria-label="Refresh" onclick={load}>
      <span class="ic" class:spin={loading}><RotateCw size={15} /></span>
    </button>
  </div>
  <div class="list">
    {#if loading && !procs.length}
      {#each [0, 1, 2] as i}
        <div class="skel" style="--i: {i}"></div>
      {/each}
    {:else}
      {#each filtered as p (p.exe)}
        {@const bound = boundTo?.(p.exe)}
        {@const front = p.exe === app.inFront}
        <button class="row" onclick={() => pick(p)}>
          <span class="avatar mono">{p.exe.replace(/[^a-z0-9]/gi, "").slice(0, 2).toUpperCase() || "?"}</span>
          <span class="text">
            <span class="t">{p.title}</span>
            <span class="e"><span class="mono">{p.exe}</span>{#if bound}<span class="rebind"> · {bound}, {boundHint}</span>{/if}</span>
          </span>
          {#if front}<span class="front">In front</span>{/if}
        </button>
      {:else}
        <div class="empty">No windows found{filter ? " for that search" : ""}</div>
      {/each}
    {/if}
  </div>
  <button class="btn browse" onclick={browse}><FolderOpen size={15} /> Browse for an .exe…</button>
</div>

<style>
  .dialog {
    position: fixed;
    z-index: 70;
    top: 50%;
    left: 50%;
    transform: translate(-50%, -50%);
    width: 440px;
    max-width: calc(100vw - 40px);
    max-height: min(520px, calc(100vh - 60px));
    display: flex;
    flex-direction: column;
    gap: 14px;
    padding: 20px;
    background: var(--elevated);
    border: 1px solid var(--line-2);
    border-radius: var(--r-xl);
    box-shadow: var(--highlight), var(--shadow-lg), 0 0 80px -30px color-mix(in oklab, var(--accent) 50%, transparent);
    animation: pop 240ms var(--ease);
    outline: none;
  }
  .close {
    position: absolute;
    top: 14px;
    right: 14px;
  }
  .head {
    padding-right: 30px;
  }
  .title {
    margin: 0;
    font-size: 17px;
    font-weight: 600;
    letter-spacing: -0.01em;
  }
  .sub {
    margin: 4px 0 0;
    font-size: 12.5px;
    color: var(--fg-muted);
  }
  .filter-row {
    display: flex;
    gap: 8px;
  }
  .search {
    position: relative;
    flex: 1;
    display: flex;
    align-items: center;
    color: var(--fg-faint);
  }
  .search :global(svg) {
    position: absolute;
    left: 11px;
    pointer-events: none;
  }
  .search .field {
    flex: 1;
    padding-left: 32px;
  }
  .ic {
    display: inline-flex;
  }
  .spin {
    animation: spin 800ms linear infinite;
  }
  .list {
    flex: 1;
    min-height: 140px;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 2px;
    margin: 0 -8px;
    padding: 0 8px;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 8px;
    border: 0;
    border-radius: var(--r);
    background: transparent;
    color: var(--fg);
    text-align: left;
    transition: background 120ms var(--ease);
  }
  .row:hover,
  .row:focus-visible {
    background: oklch(1 0 0 / 0.06);
    outline: none;
  }
  .avatar {
    width: 32px;
    height: 32px;
    flex: 0 0 32px;
    display: grid;
    place-items: center;
    border-radius: 9px;
    background: var(--surface-3);
    font-size: 11px;
    font-weight: 600;
    color: var(--fg-muted);
  }
  .text {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 1px;
    min-width: 0;
  }
  .t {
    font-size: 13px;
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
  .rebind {
    color: var(--accent);
  }
  .front {
    flex-shrink: 0;
    padding: 2px 8px;
    border-radius: 99px;
    background: var(--ok-soft);
    font-size: 11px;
    color: var(--ok);
  }
  .skel {
    height: 48px;
    border-radius: var(--r);
    background: linear-gradient(90deg, oklch(1 0 0 / 0.03) 25%, oklch(1 0 0 / 0.07) 50%, oklch(1 0 0 / 0.03) 75%);
    background-size: 200% 100%;
    animation: shimmer 1.2s linear infinite;
    animation-delay: calc(var(--i) * 120ms);
  }
  .empty {
    margin: 8px 0;
    padding: 24px;
    border: 1px dashed var(--line-3);
    border-radius: var(--r);
    font-size: 12.5px;
    color: var(--fg-faint);
    text-align: center;
  }
  .browse {
    width: 100%;
  }
</style>
