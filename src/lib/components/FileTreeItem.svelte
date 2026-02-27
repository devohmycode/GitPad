<script lang="ts">
  import type { FileEntry } from '$lib/stores/vault.svelte';
  import { editorState } from '$lib/stores/editor.svelte';
  import FileTreeItem from './FileTreeItem.svelte';

  let {
    entry,
    depth = 0,
    onFileSelect,
  }: {
    entry: FileEntry;
    depth?: number;
    onFileSelect: (path: string, name: string) => void;
  } = $props();

  let expanded = $state(false);

  function toggle() {
    if (entry.is_dir) {
      expanded = !expanded;
    } else {
      onFileSelect(entry.path, entry.name);
    }
  }

  function isMarkdown(name: string): boolean {
    return /\.(md|mdx|markdown)$/i.test(name);
  }

  const isActive = $derived(editorState.currentFile === entry.path);
</script>

<div class="tree-item" class:active={isActive}>
  <button
    class="tree-row"
    style="padding-left: {depth * 16 + 8}px"
    onclick={toggle}
    title={entry.path}
  >
    {#if entry.is_dir}
      <span class="icon chevron" class:expanded>{expanded ? '▾' : '▸'}</span>
      <span class="icon folder">{expanded ? '📂' : '📁'}</span>
    {:else}
      <span class="icon spacer"></span>
      <span class="icon file">{isMarkdown(entry.name) ? '📝' : '📄'}</span>
    {/if}
    <span class="name" class:is-dir={entry.is_dir}>{entry.name}</span>
  </button>
</div>

{#if entry.is_dir && expanded && entry.children}
  {#each entry.children as child (child.path)}
    <FileTreeItem entry={child} depth={depth + 1} {onFileSelect} />
  {/each}
{/if}

<style>
  .tree-item {
    width: 100%;
  }

  .tree-row {
    display: flex;
    align-items: center;
    gap: 4px;
    width: 100%;
    border: none;
    background: transparent;
    color: var(--text-secondary);
    font-size: 13px;
    font-family: var(--font-sans);
    padding: 3px 8px;
    cursor: pointer;
    text-align: left;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .tree-row:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .active .tree-row {
    background: var(--bg-surface);
    color: var(--text-primary);
  }

  .icon {
    flex-shrink: 0;
    font-size: 12px;
    width: 16px;
    text-align: center;
  }

  .spacer {
    width: 16px;
  }

  .name {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .name.is-dir {
    font-weight: 500;
  }
</style>
