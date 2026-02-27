<script lang="ts">
  import TitleBar from '$lib/components/TitleBar.svelte';
  import Sidebar from '$lib/components/Sidebar.svelte';
  import Editor from '$lib/components/Editor.svelte';
  import StatusBar from '$lib/components/StatusBar.svelte';
</script>

<div class="app-layout">
  <TitleBar />
  <Sidebar />
  <Editor />
  <StatusBar />
</div>

<style>
  .app-layout {
    height: 100vh;
    display: grid;
    grid-template-rows: var(--titlebar-height) 1fr var(--statusbar-height);
    grid-template-columns: var(--sidebar-width) 1fr;
    grid-template-areas:
      "titlebar  titlebar"
      "sidebar   editor"
      "statusbar statusbar";
  }
</style>
