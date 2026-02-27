<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import TitleBar from '$lib/components/TitleBar.svelte';
  import Sidebar from '$lib/components/Sidebar.svelte';
  import Editor from '$lib/components/Editor.svelte';
  import StatusBar from '$lib/components/StatusBar.svelte';

  let editor: Editor;

  async function handleFileSelect(path: string, name: string) {
    try {
      const content: string = await invoke('read_file', { filePath: path });
      editor.loadContent(content, path, name);
    } catch (e) {
      console.error('Failed to open file:', e);
    }
  }
</script>

<div class="app-layout">
  <TitleBar />
  <Sidebar onFileSelect={handleFileSelect} />
  <Editor bind:this={editor} />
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
