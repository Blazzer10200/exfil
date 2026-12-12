<script lang="ts">
  import "../app.css";
  // Ember type stack: Geist (UI) + Geist Mono (values). Variable fonts; the
  // browser only fetches the unicode-range subsets a page actually uses.
  import "@fontsource-variable/geist";
  import "@fontsource-variable/geist-mono";

  let { children } = $props();
</script>

{@render children()}
