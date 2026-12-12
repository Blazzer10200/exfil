<script lang="ts">
  // Two-click destructive button: the first click arms it (fills red, shows
  // `confirm`), the second runs. Disarms after 4s, on Escape, or on blur.
  // `icon` = a square trash button until armed.
  import { Trash2 } from "lucide-svelte";

  interface Props {
    label: string;
    confirm?: string;
    size?: "sm" | "";
    icon?: boolean;
    onconfirm: () => void;
  }
  let { label, confirm = "Click to confirm", size = "", icon = false, onconfirm }: Props = $props();
  let armed = $state(false);
  let timer: ReturnType<typeof setTimeout> | undefined;

  function disarm() {
    clearTimeout(timer);
    armed = false;
  }
  function click() {
    if (!armed) {
      armed = true;
      clearTimeout(timer);
      timer = setTimeout(disarm, 4000);
      return;
    }
    disarm();
    onconfirm();
  }
  $effect(() => () => clearTimeout(timer));
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && armed && disarm()} />

<button
  class="btn danger {size}"
  class:ghost={icon && !armed}
  class:icon={icon && !armed}
  class:armed
  title={icon && !armed ? label : undefined}
  aria-label={armed ? confirm : label}
  onclick={click}
  onblur={disarm}
>
  {#if armed}{confirm}{:else if icon}<Trash2 size={15} />{:else}{label}{/if}
</button>
