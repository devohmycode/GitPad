<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { vaultState, type FileEntry } from '$lib/stores/vault.svelte';
  import { refreshGitStatus, refreshGitLog, gitState } from '$lib/stores/git.svelte';
  import FileTreeItem from './FileTreeItem.svelte';
  import GitPanel from './GitPanel.svelte';
  import SearchPanel from './SearchPanel.svelte';

  let { onFileSelect }: { onFileSelect: (path: string, name: string) => void } = $props();

  type SidebarTab = 'explorer' | 'git' | 'search';
  let activeTab = $state<SidebarTab>('explorer');

  const changedFileCount = $derived(
    Object.values(gitState.files).filter((s) => s !== 'Ignored').length
  );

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
        // Check git status for this vault
        refreshGitStatus();
        refreshGitLog();
      }
    } catch (e) {
      console.error('Failed to open vault:', e);
    }
  }

  export function showGit() {
    activeTab = 'git';
    refreshGitStatus();
    refreshGitLog();
  }

  export function showSearch() {
    activeTab = 'search';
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
  <div class="sidebar-tabs">
    <button
      class="tab-btn"
      class:active={activeTab === 'explorer'}
      onclick={() => activeTab = 'explorer'}
      title="Explorer"
    >
      <svg width="18" height="18" viewBox="0 0 16 16" fill="none">
        <path d="M1.5 2.5h5l1.5 1.5h6.5v9h-13z" stroke="currentColor" stroke-width="1.2" fill="none"/>
        <path d="M1.5 6h13" stroke="currentColor" stroke-width="1.2"/>
      </svg>
    </button>
    <button
      class="tab-btn"
      class:active={activeTab === 'git'}
      onclick={() => activeTab = 'git'}
      title="Source Control"
    >
      <svg width="18" height="18" viewBox="0 0 16 16" fill="currentColor">
        <path d="M9.5 3.25a2.25 2.25 0 1 1 3 2.122V6A2.5 2.5 0 0 1 10 8.5H6a1 1 0 0 0-1 1v1.128a2.251 2.251 0 1 1-1.5 0V5.372a2.25 2.25 0 1 1 1.5 0v1.836A2.493 2.493 0 0 1 6 7h4a1 1 0 0 0 1-1v-.628A2.25 2.25 0 0 1 9.5 3.25Z"/>
      </svg>
      {#if changedFileCount > 0}
        <span class="badge">{changedFileCount}</span>
      {/if}
    </button>
    <button
      class="tab-btn"
      class:active={activeTab === 'search'}
      onclick={() => activeTab = 'search'}
      title="Search"
    >
      <svg width="18" height="18" viewBox="0 0 16 16" fill="none">
        <circle cx="7" cy="7" r="4.5" stroke="currentColor" stroke-width="1.2"/>
        <path d="M10.5 10.5L14 14" stroke="currentColor" stroke-width="1.2" stroke-linecap="round"/>
      </svg>
    </button>
  </div>

  <div class="sidebar-header">
    <span class="sidebar-label">
      {#if activeTab === 'explorer'}
        {vaultState.name ? vaultState.name.toUpperCase() : 'EXPLORER'}
      {:else if activeTab === 'git'}
        SOURCE CONTROL
      {:else}
        SEARCH
      {/if}
    </span>
    {#if activeTab === 'explorer'}
      <button class="header-btn" onclick={openVault} title="Open Vault">
        <svg width="16" height="16" viewBox="0 0 16 16" fill="none">
          <path d="M1.5 2.5h5l1.5 1.5h6.5v9h-13z" stroke="currentColor" stroke-width="1.2" fill="none"/>
          <path d="M1.5 6h13" stroke="currentColor" stroke-width="1.2"/>
        </svg>
      </button>
    {:else if activeTab === 'git'}
      <button class="header-btn" onclick={() => { refreshGitStatus(); refreshGitLog(); }} title="Refresh">
        <svg width="16" height="16" viewBox="0 0 16 16" fill="none">
          <path d="M13.5 8a5.5 5.5 0 1 1-1.3-3.5" stroke="currentColor" stroke-width="1.2"/>
          <path d="M13.5 2v3h-3" stroke="currentColor" stroke-width="1.2"/>
        </svg>
      </button>
    {/if}
  </div>

  <div class="sidebar-content">
    {#if activeTab === 'explorer'}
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
    {:else if activeTab === 'git'}
      <GitPanel />
    {:else}
      <SearchPanel {onFileSelect} />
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

  .sidebar-tabs {
    display: flex;
    border-bottom: 1px solid var(--border-color);
    flex-shrink: 0;
  }

  .tab-btn {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 4px;
    height: 36px;
    border: none;
    border-bottom: 2px solid transparent;
    background: transparent;
    color: var(--text-muted);
    cursor: pointer;
    position: relative;
  }

  .tab-btn:hover {
    color: var(--text-primary);
    background: var(--bg-hover);
  }

  .tab-btn.active {
    color: var(--text-primary);
    border-bottom-color: var(--accent);
  }

  .badge {
    font-size: 9px;
    font-weight: 700;
    min-width: 16px;
    height: 16px;
    display: flex;
    align-items: center;
    justify-content: center;
    background: var(--accent);
    color: var(--bg-primary);
    border-radius: 8px;
    padding: 0 4px;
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
