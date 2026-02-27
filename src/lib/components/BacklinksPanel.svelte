<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { editorState } from '$lib/stores/editor.svelte';
  import { vaultState } from '$lib/stores/vault.svelte';

  let {
    onFileSelect,
  }: {
    onFileSelect: (path: string, name: string) => void;
  } = $props();

  interface BacklinkEntry {
    source_path: string;
    source_name: string;
    line_number: number;
    context: string;
  }

  let backlinks = $state<BacklinkEntry[]>([]);
  let loading = $state(false);

  $effect(() => {
    const filePath = editorState.currentFile;
    const vaultPath = vaultState.path;
    if (!filePath || !vaultPath) {
      backlinks = [];
      return;
    }
    loading = true;
    invoke('get_backlinks', { vaultPath, filePath })
      .then((result) => {
        backlinks = result as BacklinkEntry[];
      })
      .catch((e) => {
        console.error('Failed to get backlinks:', e);
        backlinks = [];
      })
      .finally(() => {
        loading = false;
      });
  });

  function handleClick(bl: BacklinkEntry) {
    onFileSelect(bl.source_path, bl.source_name);
  }
</script>

<div class="backlinks-panel">
  <div class="backlinks-header">
    Backlinks
    {#if backlinks.length > 0}
      <span class="backlinks-count">{backlinks.length}</span>
    {/if}
  </div>
  <div class="backlinks-list">
    {#if loading}
      <div class="backlinks-empty">Loading...</div>
    {:else if !editorState.currentFile}
      <div class="backlinks-empty">No file open</div>
    {:else if backlinks.length === 0}
      <div class="backlinks-empty">No backlinks found</div>
    {:else}
      {#each backlinks as bl (bl.source_path + ':' + bl.line_number)}
        <button class="backlink-item" onclick={() => handleClick(bl)}>
          <span class="backlink-file">{bl.source_name}</span>
          <span class="backlink-line">:{bl.line_number}</span>
          <span class="backlink-context">{bl.context}</span>
        </button>
      {/each}
    {/if}
  </div>
</div>

<style>
  .backlinks-panel {
    display: flex;
    flex-direction: column;
    height: 100%;
    overflow: hidden;
  }

  .backlinks-header {
    padding: 8px 12px;
    font-size: 11px;
    font-weight: 600;
    color: var(--text-muted);
    border-bottom: 1px solid var(--border-color);
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .backlinks-count {
    font-size: 10px;
    font-weight: 400;
    padding: 1px 5px;
    border-radius: 8px;
    background: var(--bg-hover);
    color: var(--text-muted);
  }

  .backlinks-list {
    flex: 1;
    overflow-y: auto;
  }

  .backlinks-list::-webkit-scrollbar {
    width: 6px;
  }

  .backlinks-list::-webkit-scrollbar-thumb {
    background: var(--bg-hover);
    border-radius: 3px;
  }

  .backlinks-empty {
    padding: 16px 12px;
    font-size: 12px;
    color: var(--text-muted);
    text-align: center;
  }

  .backlink-item {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    padding: 6px 12px;
    border: none;
    background: transparent;
    color: var(--text-primary);
    font-size: 12px;
    cursor: pointer;
    width: 100%;
    text-align: left;
    font-family: var(--font-sans);
  }

  .backlink-item:hover {
    background: var(--bg-hover);
  }

  .backlink-file {
    font-weight: 600;
    color: var(--accent);
  }

  .backlink-line {
    color: var(--text-muted);
    font-family: var(--font-mono);
    font-size: 11px;
  }

  .backlink-context {
    width: 100%;
    font-family: var(--font-mono);
    font-size: 11px;
    color: var(--text-secondary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
