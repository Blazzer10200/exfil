<script lang="ts">
  // Ember shell: sidebar (presets · nav · status) + main view + floating
  // toasts. The program picker lives here because the sidebar, the Color view
  // and the Games view all open it.
  import { onMount } from "svelte";
  import Sidebar from "$lib/Sidebar.svelte";
  import Toasts from "$lib/Toasts.svelte";
  import ColorView from "$lib/ColorView.svelte";
  import GamesView from "$lib/GamesView.svelte";
  import SettingsView from "$lib/SettingsView.svelte";
  import ProgramPicker from "$lib/ProgramPicker.svelte";
  import { app } from "$lib/state.svelte";

  let ready = $state(false);
  onMount(() => {
    app.boot().finally(() => (ready = true));
    return () => app.dispose();
  });
  const close = () => (app.picker = null);
</script>

<div class="shell" style="--tint: {app.activeAccent}">
  <Sidebar />
  <main class="main" class:dots={app.grid}>
    <div class="glow" aria-hidden="true"></div>
    {#if ready}
      {#key app.view}
        <div class="view">
          {#if app.view === "color"}
            <ColorView />
          {:else if app.view === "games"}
            <GamesView />
          {:else}
            <SettingsView />
          {/if}
        </div>
      {/key}
    {/if}
    <Toasts />
  </main>
</div>

{#if app.picker === "create"}
  <ProgramPicker
    title="New preset from a game"
    sub="Creates a preset named after the game and binds it"
    onpick={(exe, t) => void app.createPresetFromGame(exe, t)}
    onclose={close}
    boundTo={app.boundTo}
    boundHint="opens it"
  />
{:else if app.picker === "bind"}
  <ProgramPicker
    title="Bind to a game"
    sub="{app.current?.name ?? 'This preset'} switches in while the program runs"
    onpick={(exe) => void app.bindPreset(app.active, exe)}
    onclose={close}
    boundTo={app.boundTo}
  />
{/if}

<style>
  .shell {
    position: fixed;
    inset: 0;
    display: flex;
    background: var(--bg);
    color: var(--fg);
  }
  .main {
    position: relative;
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    isolation: isolate;
  }
  .main.dots {
    background: var(--dots);
  }
  /* Ambient light from the active preset's colour, top-right of the view. */
  .glow {
    position: absolute;
    inset: 0;
    z-index: -1;
    pointer-events: none;
    background: radial-gradient(900px 420px at 85% -12%, color-mix(in oklab, var(--tint) 11%, transparent), transparent 70%);
    transition: background 400ms var(--ease);
  }
  .view {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    animation: fade 200ms var(--ease);
  }
</style>
