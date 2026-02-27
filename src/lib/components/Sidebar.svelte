<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { vaultState, type FileEntry } from '$lib/stores/vault.svelte';
  import FileTreeItem from './FileTreeItem.svelte';

  let { onFileSelect }: { onFileSelect: (path: string, name: string) => void } = $props();

  export async function openVault() {
    try {
      const { open } = await import('@tauri-apps/plugin-dialog');
      const selected = await open({ directory: true, multiple: false });
      if (selected) {
        const vaultPath = typeof selected === 'string' ? selected : String(selected);
        const files: FileEntry[] = await invoke('list_vault_files', { vaultPath });
        const name = vaultPath.split(/[/\\]/).pop() || vaultPath;
        vaultState.path = vaultPath;
        vaultState.name = name;
        vaultState.files = files;
      }
    } catch (e) {
      console.error('Failed to open vault:', e);
    }
  }

  export async function refreshFiles() {
    if (!vaultState.path) return;
    try {
      const files: FileEntry[] = await invoke('list_vault_files', { vaultPath: vaultState.path });
      vaultState.files = files;
    } catch (e) {
      console.error('Failed to refresh files:', e);
    }
  }
</script>

<aside class="sidebar">
  <div class="sidebar-header">
    <span class="sidebar-label">
      {vaultState.name ? vaultState.name.toUpperCase() : 'EXPLORER'}
    </span>
    <button class="header-btn" onclick={openVault} title="Open Vault">
      <svg width="16" height="16" viewBox="0 0 16 16" fill="none">
        <path d="M1.5 2.5h5l1.5 1.5h6.5v9h-13z" stroke="currentColor" stroke-width="1.2" fill="none"/>
        <path d="M1.5 6h13" stroke="currentColor" stroke-width="1.2"/>
      </svg>
    </button>
  </div>

  <div class="sidebar-content">
    {#if vaultState.files.length > 0}
      {#each vaultState.files as entry (entry.path)}
        <FileTreeItem {entry} {onFileSelect} />
      {/each}
    {:else}
      <div class="sidebar-empty">
        <p>No vault open</p>
        <button class="open-btn" onclick={openVault}>Open Vault</button>
      </div>
    {/if}
  </div>
</aside>

<style>
  .sidebar {
    grid-area: sidebar;
    background: var(--bg-secondary);
    border-right: 1px solid var(--border-color);
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .sidebar-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 8px 12px;
    height: 36px;
    flex-shrink: 0;
  }

  .sidebar-label {
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.5px;
    color: var(--text-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .header-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 24px;
    height: 24px;
    border: none;
    background: transparent;
    color: var(--text-muted);
    cursor: pointer;
    border-radius: 4px;
    flex-shrink: 0;
  }

  .header-btn:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .sidebar-content {
    flex: 1;
    overflow-y: auto;
    overflow-x: hidden;
  }

  .sidebar-content::-webkit-scrollbar {
    width: 6px;
  }

  .sidebar-content::-webkit-scrollbar-thumb {
    background: var(--bg-hover);
    border-radius: 3px;
  }

  .sidebar-empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 12px;
    padding: 32px 16px;
  }

  .sidebar-empty p {
    font-size: 12px;
    color: var(--text-muted);
  }

  .open-btn {
    padding: 6px 16px;
    border: 1px solid var(--border-color);
    border-radius: 4px;
    background: var(--bg-surface);
    color: var(--text-primary);
    font-size: 12px;
    cursor: pointer;
    font-family: var(--font-sans);
  }

  .open-btn:hover {
    background: var(--bg-hover);
    border-color: var(--accent);
  }
</style>
