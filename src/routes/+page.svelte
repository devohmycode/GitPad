<script lang="ts">
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import TitleBar from '$lib/components/TitleBar.svelte';
  import Sidebar from '$lib/components/Sidebar.svelte';
  import Editor from '$lib/components/Editor.svelte';
  import StatusBar from '$lib/components/StatusBar.svelte';
  import CommandPalette from '$lib/components/CommandPalette.svelte';
  import { themeState, toggleTheme } from '$lib/stores/theme.svelte';

  let editor: Editor;
  let sidebar: Sidebar;
  let paletteOpen = $state(false);

  async function handleFileSelect(path: string, name: string) {
    try {
      const content: string = await invoke('read_file', { filePath: path });
      editor.loadContent(content, path, name);
    } catch (e) {
      console.error('Failed to open file:', e);
    }
  }

  function handleOpenVault() {
    sidebar.openVault();
  }

  function handleShowGit() {
    sidebar.showGit();
  }

  onMount(() => {
    function onKeydown(e: KeyboardEvent) {
      if ((e.ctrlKey || e.metaKey) && e.key === 'p') {
        e.preventDefault();
        paletteOpen = !paletteOpen;
      }
    }
    window.addEventListener('keydown', onKeydown);
    return () => window.removeEventListener('keydown', onKeydown);
  });
</script>

<div class="app-layout" data-theme={themeState.theme}>
  <TitleBar />
  <Sidebar bind:this={sidebar} onFileSelect={handleFileSelect} />
  <Editor bind:this={editor} />
  <StatusBar />
  <CommandPalette
    bind:open={paletteOpen}
    onFileSelect={handleFileSelect}
    onOpenVault={handleOpenVault}
    onToggleTheme={toggleTheme}
    onShowGit={handleShowGit}
  />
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
