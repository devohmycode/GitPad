<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import type { FileEntry } from '$lib/stores/vault.svelte';
  import { editorState } from '$lib/stores/editor.svelte';
  import { getFileStatus, type GitFileStatus } from '$lib/stores/git.svelte';
  import FileTreeItem from './FileTreeItem.svelte';

  let {
    entry,
    depth = 0,
    onFileSelect,
    onRefresh,
  }: {
    entry: FileEntry;
    depth?: number;
    onFileSelect: (path: string, name: string, lineNumber?: number) => void;
    onRefresh?: () => void;
  } = $props();

  let expanded = $state(false);
  let contextMenu = $state<{ x: number; y: number } | null>(null);
  let renaming = $state(false);
  let renameValue = $state('');
  let renameInput: HTMLInputElement;

  function toggle() {
    if (entry.is_dir) {
      expanded = !expanded;
    } else {
      onFileSelect(entry.path, entry.name);
    }
  }

  function handleContext(e: MouseEvent) {
    e.preventDefault();
    contextMenu = { x: e.clientX, y: e.clientY };
  }

  function closeContext() {
    contextMenu = null;
  }

  function startRename() {
    closeContext();
    renameValue = entry.name;
    renaming = true;
    requestAnimationFrame(() => {
      if (renameInput) {
        renameInput.focus();
        // Select name without extension for files
        if (!entry.is_dir) {
          const dotIdx = renameValue.lastIndexOf('.');
          renameInput.setSelectionRange(0, dotIdx > 0 ? dotIdx : renameValue.length);
        } else {
          renameInput.select();
        }
      }
    });
  }

  async function submitRename() {
    const newName = renameValue.trim();
    renaming = false;
    if (!newName || newName === entry.name) return;
    try {
      await invoke('rename_entry', { oldPath: entry.path, newName });
      onRefresh?.();
    } catch (e) {
      console.error('Rename failed:', e);
    }
  }

  function handleRenameKey(e: KeyboardEvent) {
    if (e.key === 'Enter') submitRename();
    if (e.key === 'Escape') { renaming = false; }
  }

  async function handleDelete() {
    closeContext();
    const label = entry.is_dir ? 'folder' : 'file';
    if (!confirm(`Delete ${label} "${entry.name}"?`)) return;
    try {
      await invoke('delete_entry', { filePath: entry.path });
      onRefresh?.();
    } catch (e) {
      console.error('Delete failed:', e);
    }
  }

  function isMarkdown(name: string): boolean {
    return /\.(md|mdx|markdown)$/i.test(name);
  }

  const isActive = $derived(editorState.currentFile === entry.path);

  const gitStatus = $derived(entry.is_dir ? null : getFileStatus(entry.path));

  const statusColor = $derived.by(() => {
    if (!gitStatus) return '';
    const colors: Record<GitFileStatus, string> = {
      Modified: 'var(--git-modified)',
      Added: 'var(--git-added)',
      Deleted: 'var(--git-deleted)',
      Renamed: 'var(--git-renamed)',
      Untracked: 'var(--git-untracked)',
      Ignored: 'var(--text-muted)',
      Conflicted: 'var(--git-conflicted)',
      Staged: 'var(--git-staged)',
      StagedModified: 'var(--git-staged)',
      StagedDeleted: 'var(--git-staged)',
      StagedRenamed: 'var(--git-staged)',
    };
    return colors[gitStatus] ?? '';
  });

  const statusBadge = $derived.by(() => {
    if (!gitStatus) return '';
    const badges: Record<string, string> = {
      Modified: 'M',
      Added: 'A',
      Deleted: 'D',
      Renamed: 'R',
      Untracked: 'U',
      Conflicted: '!',
      Staged: 'S',
      StagedModified: 'SM',
      StagedDeleted: 'SD',
      StagedRenamed: 'SR',
    };
    return badges[gitStatus] ?? '';
  });
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="tree-item" class:active={isActive}>
  {#if renaming}
    <div class="tree-row rename-row" style="padding-left: {depth * 16 + 8}px">
      {#if entry.is_dir}
        <span class="icon folder">📁</span>
      {:else}
        <span class="icon spacer"></span>
        <span class="icon file">{isMarkdown(entry.name) ? '📝' : '📄'}</span>
      {/if}
      <input
        class="rename-input"
        bind:this={renameInput}
        bind:value={renameValue}
        onkeydown={handleRenameKey}
        onblur={() => { renaming = false; }}
      />
    </div>
  {:else}
    <button
      class="tree-row"
      style="padding-left: {depth * 16 + 8}px"
      onclick={toggle}
      oncontextmenu={handleContext}
      title={entry.path}
    >
      {#if entry.is_dir}
        <span class="icon chevron" class:expanded>{expanded ? '▾' : '▸'}</span>
        <span class="icon folder">{expanded ? '📂' : '📁'}</span>
      {:else}
        <span class="icon spacer"></span>
        <span class="icon file">{isMarkdown(entry.name) ? '📝' : '📄'}</span>
      {/if}
      <span class="name" class:is-dir={entry.is_dir} style={statusColor ? `color: ${statusColor}` : ''}>{entry.name}</span>
      {#if statusBadge}
        <span class="git-badge" style="color: {statusColor}">{statusBadge}</span>
      {/if}
    </button>
  {/if}
</div>

{#if contextMenu}
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="ctx-backdrop" onclick={closeContext}></div>
  <div class="ctx-menu" style="left: {contextMenu.x}px; top: {contextMenu.y}px">
    <button class="ctx-item" onclick={startRename}>Rename</button>
    <button class="ctx-item ctx-danger" onclick={handleDelete}>Delete</button>
  </div>
{/if}

{#if entry.is_dir && expanded && entry.children}
  {#each entry.children as child (child.path)}
    <FileTreeItem entry={child} depth={depth + 1} {onFileSelect} {onRefresh} />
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

  .git-badge {
    margin-left: auto;
    font-size: 10px;
    font-weight: 600;
    font-family: var(--font-mono);
    flex-shrink: 0;
    padding-right: 4px;
  }

  .rename-row {
    display: flex;
    align-items: center;
    gap: 4px;
    padding-top: 2px;
    padding-bottom: 2px;
  }

  .rename-input {
    flex: 1;
    padding: 1px 4px;
    border: 1px solid var(--accent);
    border-radius: 3px;
    background: var(--bg-primary);
    color: var(--text-primary);
    font-size: 12px;
    font-family: var(--font-sans);
    outline: none;
    min-width: 0;
  }

  .ctx-backdrop {
    position: fixed;
    inset: 0;
    z-index: 998;
  }

  .ctx-menu {
    position: fixed;
    z-index: 999;
    min-width: 120px;
    background: var(--bg-secondary);
    border: 1px solid var(--border-color);
    border-radius: 6px;
    box-shadow: 0 4px 16px rgba(0,0,0,0.25);
    padding: 4px 0;
    overflow: hidden;
  }

  .ctx-item {
    display: block;
    width: 100%;
    padding: 6px 12px;
    border: none;
    background: transparent;
    color: var(--text-primary);
    font-size: 12px;
    font-family: var(--font-sans);
    text-align: left;
    cursor: pointer;
  }

  .ctx-item:hover {
    background: var(--accent);
    color: var(--bg-primary);
  }

  .ctx-danger:hover {
    background: var(--git-deleted);
  }
</style>
