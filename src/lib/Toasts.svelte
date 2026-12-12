<script lang="ts">
  // Floating toast pill, bottom-centre of the main area. One at a time (the
  // store replaces the current one); errors may carry an action button.
  import { Check, CircleAlert, Info, LoaderCircle } from "lucide-svelte";
  import { toast } from "./toast.svelte";

  const t = $derived(toast.current);
</script>

<div class="dock" aria-live="polite">
  {#if t}
    {#key t}
      <div class="toast {t.kind}" role={t.kind === "error" ? "alert" : "status"}>
        <span class="ic">
          {#if t.spin}
            <span class="spin"><LoaderCircle size={15} /></span>
          {:else if t.kind === "ok"}
            <Check size={15} strokeWidth={2.4} />
          {:else if t.kind === "error"}
            <CircleAlert size={15} />
          {:else}
            <Info size={15} />
          {/if}
        </span>
        <span class="msg">{t.msg}</span>
        {#if t.action}
          <button class="action" onclick={t.action.run}>{t.action.label}</button>
        {/if}
      </div>
    {/key}
  {/if}
</div>

<style>
  .dock {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 64px; /* above the Color footer (Save / Revert) */
    z-index: 50;
    display: flex;
    justify-content: center;
    pointer-events: none;
  }
  .toast {
    pointer-events: auto;
    max-width: min(560px, calc(100% - 48px));
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 8px 14px 8px 10px;
    border-radius: 99px;
    background: oklch(0.25 0.006 60 / 0.92);
    backdrop-filter: blur(12px);
    border: 1px solid var(--line-2);
    box-shadow: var(--highlight), var(--shadow-lg);
    font-size: 13px;
    color: var(--fg);
    animation: rise 220ms var(--ease);
  }
  .ic {
    width: 22px;
    height: 22px;
    flex: 0 0 22px;
    display: grid;
    place-items: center;
    border-radius: 50%;
  }
  .ok .ic {
    background: var(--ok-soft);
    color: var(--ok);
  }
  .info .ic {
    background: var(--accent-soft);
    color: var(--accent);
  }
  .error {
    border-color: color-mix(in oklab, var(--danger) 40%, transparent);
  }
  .error .ic {
    background: var(--danger-soft);
    color: var(--danger);
  }
  .msg {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .spin {
    display: inline-flex;
    animation: spin 900ms linear infinite;
  }
  .action {
    margin-left: 4px;
    height: 24px;
    padding: 0 10px;
    border: 0;
    border-radius: 99px;
    background: oklch(1 0 0 / 0.1);
    font-size: 12px;
    font-weight: 600;
    color: var(--fg);
  }
  .action:hover {
    background: oklch(1 0 0 / 0.16);
  }
</style>
