<script lang="ts">
  import '../app.css';
  import { onMount } from 'svelte';
  import type { Snippet } from 'svelte';
  import { themeState, applyTheme } from '$lib/stores/theme.svelte';

  let { children }: { children: Snippet } = $props();

  onMount(() => {
    applyTheme(themeState.theme);
  });
</script>

{@render children()}
