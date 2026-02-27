<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { vaultState, type FileEntry } from '$lib/stores/vault.svelte';
  import { refreshGitStatus, refreshGitLog, gitState } from '$lib/stores/git.svelte';
  import FileTreeItem from './FileTreeItem.svelte';
  import GitPanel from './GitPanel.svelte';
  import SearchPanel from './SearchPanel.svelte';
  import BacklinksPanel from './BacklinksPanel.svelte';
  import TagsPanel from './TagsPanel.svelte';

  let { onFileSelect, collapsed = false, onToggleCollapse }: {
    onFileSelect: (path: string, name: string, lineNumber?: number) => void;
    collapsed?: boolean;
    onToggleCollapse?: () => void;
  } = $props();

  type SidebarTab = 'explorer' | 'git' | 'search' | 'backlinks' | 'tags';
  let activeTab = $state<SidebarTab>('explorer');
  let creatingType = $state<'file' | 'folder' | null>(null);
  let createName = $state('');
  let createInput: HTMLInputElement;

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

  function startCreate(type: 'file' | 'folder') {
    creatingType = type;
    createName = '';
    requestAnimationFrame(() => createInput?.focus());
  }

  async function submitCreate() {
    const name = createName.trim();
    if (!name || !vaultState.path) { creatingType = null; return; }
    try {
      if (creatingType === 'file') {
        const relPath = name.endsWith('.md') ? name : `${name}.md`;
        const fullPath: string = await invoke('create_file', { vaultPath: vaultState.path, relativePath: relPath });
        await refreshFiles();
        onFileSelect(fullPath, relPath.split('/').pop() || relPath);
      } else {
        await invoke('create_folder', { vaultPath: vaultState.path, relativePath: name });
        await refreshFiles();
      }
    } catch (e) {
      console.error('Failed to create:', e);
    }
    creatingType = null;
  }

  function handleCreateKey(e: KeyboardEvent) {
    if (e.key === 'Enter') submitCreate();
    if (e.key === 'Escape') creatingType = null;
  }
</script>

<aside class="sidebar" class:collapsed>
  <div class="sidebar-tabs">
    <button
      class="glass-btn"
      class:active={activeTab === 'explorer'}
      onclick={() => activeTab = 'explorer'}
      title="Explorer"
    >
      <span class="glass-bg" style="background: linear-gradient(hsl(223,90%,50%), hsl(208,90%,50%))"></span>
      <span class="glass-front">
        <svg width="16" height="16" viewBox="0 0 16 16" fill="none">
          <path d="M1.5 2.5h5l1.5 1.5h6.5v9h-13z" stroke="currentColor" stroke-width="1.2" fill="none"/>
          <path d="M1.5 6h13" stroke="currentColor" stroke-width="1.2"/>
        </svg>
      </span>
    </button>
    <button
      class="glass-btn"
      class:active={activeTab === 'git'}
      onclick={() => activeTab = 'git'}
      title="Source Control"
    >
      <span class="glass-bg" style="background: linear-gradient(hsl(283,90%,50%), hsl(268,90%,50%))"></span>
      <span class="glass-front">
        <svg width="16" height="16" viewBox="0 0 16 16" fill="currentColor">
          <path d="M9.5 3.25a2.25 2.25 0 1 1 3 2.122V6A2.5 2.5 0 0 1 10 8.5H6a1 1 0 0 0-1 1v1.128a2.251 2.251 0 1 1-1.5 0V5.372a2.25 2.25 0 1 1 1.5 0v1.836A2.493 2.493 0 0 1 6 7h4a1 1 0 0 0 1-1v-.628A2.25 2.25 0 0 1 9.5 3.25Z"/>
        </svg>
      </span>
      {#if changedFileCount > 0}
        <span class="badge">{changedFileCount}</span>
      {/if}
    </button>
    <button
      class="glass-btn"
      class:active={activeTab === 'search'}
      onclick={() => activeTab = 'search'}
      title="Search"
    >
      <span class="glass-bg" style="background: linear-gradient(hsl(123,90%,40%), hsl(108,90%,40%))"></span>
      <span class="glass-front">
        <svg width="16" height="16" viewBox="0 0 16 16" fill="none">
          <circle cx="7" cy="7" r="4.5" stroke="currentColor" stroke-width="1.2"/>
          <path d="M10.5 10.5L14 14" stroke="currentColor" stroke-width="1.2" stroke-linecap="round"/>
        </svg>
      </span>
    </button>
    <button
      class="glass-btn"
      class:active={activeTab === 'backlinks'}
      onclick={() => activeTab = 'backlinks'}
      title="Backlinks"
    >
      <span class="glass-bg" style="background: linear-gradient(hsl(33,90%,50%), hsl(18,90%,50%))"></span>
      <span class="glass-front">
        <svg width="16" height="16" viewBox="0 0 16 16" fill="none">
          <path d="M6 4H3.5a2.5 2.5 0 0 0 0 5H6" stroke="currentColor" stroke-width="1.2" stroke-linecap="round"/>
          <path d="M10 4h2.5a2.5 2.5 0 0 1 0 5H10" stroke="currentColor" stroke-width="1.2" stroke-linecap="round"/>
          <path d="M5 6.5h6" stroke="currentColor" stroke-width="1.2" stroke-linecap="round"/>
          <path d="M4 12l2-2M12 12l-2-2" stroke="currentColor" stroke-width="1" stroke-linecap="round"/>
        </svg>
      </span>
    </button>
    <button
      class="glass-btn"
      class:active={activeTab === 'tags'}
      onclick={() => activeTab = 'tags'}
      title="Tags"
    >
      <span class="glass-bg" style="background: linear-gradient(hsl(43,90%,50%), hsl(28,90%,50%))"></span>
      <span class="glass-front">
        <svg width="16" height="16" viewBox="0 0 16 16" fill="none">
          <path d="M2 8.5V3a1 1 0 0 1 1-1h5.5L14 7.5 8.5 13 2 8.5z" stroke="currentColor" stroke-width="1.2" fill="none"/>
          <circle cx="5.5" cy="5.5" r="1" fill="currentColor"/>
        </svg>
      </span>
    </button>
  </div>

  <div class="sidebar-header">
    <span class="sidebar-label">
      {#if activeTab === 'explorer'}
        {vaultState.name ? vaultState.name.toUpperCase() : 'EXPLORER'}
      {:else if activeTab === 'git'}
        SOURCE CONTROL
      {:else if activeTab === 'search'}
        SEARCH
      {:else if activeTab === 'backlinks'}
        BACKLINKS
      {:else if activeTab === 'tags'}
        TAGS
      {/if}
    </span>
    <div class="header-actions">
      {#if activeTab === 'explorer'}
        <button class="header-btn" onclick={() => startCreate('file')} title="New File">
          <svg width="16" height="16" viewBox="0 0 16 16" fill="none">
            <path d="M3 2h6l4 4v8H3V2z" stroke="currentColor" stroke-width="1.2"/>
            <path d="M8 7v4M6 9h4" stroke="currentColor" stroke-width="1.2" stroke-linecap="round"/>
          </svg>
        </button>
        <button class="header-btn" onclick={() => startCreate('folder')} title="New Folder">
          <svg width="16" height="16" viewBox="0 0 16 16" fill="none">
            <path d="M1.5 3h5l1.5 1.5h6.5v8.5h-13z" stroke="currentColor" stroke-width="1.2"/>
            <path d="M8 7.5v3M6.5 9h3" stroke="currentColor" stroke-width="1.2" stroke-linecap="round"/>
          </svg>
        </button>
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
      {#if onToggleCollapse}
        <button class="header-btn collapse-btn" onclick={onToggleCollapse} title="Collapse Sidebar (Ctrl+B)">
          <svg width="16" height="16" viewBox="0 0 16 16" fill="none">
            <path d="M10 3L5 8l5 5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>
          </svg>
        </button>
      {/if}
    </div>
  </div>

  <div class="sidebar-content">
    {#if activeTab === 'explorer'}
      {#if creatingType}
        <div class="create-inline">
          <span class="create-icon">{creatingType === 'file' ? '📝' : '📁'}</span>
          <input
            class="create-input"
            bind:this={createInput}
            bind:value={createName}
            placeholder={creatingType === 'file' ? 'filename.md' : 'folder name'}
            onkeydown={handleCreateKey}
            onblur={() => { creatingType = null; }}
          />
        </div>
      {/if}
      {#if vaultState.files.length > 0}
        {#each vaultState.files as entry (entry.path)}
          <FileTreeItem {entry} {onFileSelect} onRefresh={refreshFiles} />
        {/each}
      {:else}
        <div class="sidebar-empty">
          <p>No vault open</p>
          <button class="open-btn" onclick={openVault}>Open Vault</button>
        </div>
      {/if}
    {:else if activeTab === 'git'}
      <GitPanel />
    {:else if activeTab === 'search'}
      <SearchPanel {onFileSelect} />
    {:else if activeTab === 'backlinks'}
      <BacklinksPanel {onFileSelect} />
    {:else if activeTab === 'tags'}
      <TagsPanel {onFileSelect} />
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
    transition: opacity 0.2s ease;
  }

  .sidebar.collapsed {
    opacity: 0;
    pointer-events: none;
  }

  .sidebar-tabs {
    display: flex;
    justify-content: center;
    gap: 8px;
    padding: 10px 8px;
    border-bottom: 1px solid var(--border-color);
    flex-shrink: 0;
  }

  .glass-btn {
    position: relative;
    width: 36px;
    height: 36px;
    border: none;
    background: transparent;
    cursor: pointer;
    perspective: 24em;
    transform-style: preserve-3d;
    -webkit-tap-highlight-color: transparent;
    color: white;
  }

  .glass-bg {
    position: absolute;
    top: 0;
    left: 0;
    width: 100%;
    height: 100%;
    border-radius: 10px;
    display: block;
    transition: opacity 0.3s cubic-bezier(0.83, 0, 0.17, 1),
                transform 0.3s cubic-bezier(0.83, 0, 0.17, 1);
    transform-origin: 100% 100%;
    transform: rotate(0deg);
    will-change: transform;
    box-shadow: 0.3em -0.3em 0.5em hsla(223, 10%, 10%, 0.15);
    opacity: 0.7;
  }

  .glass-btn:hover .glass-bg,
  .glass-btn.active .glass-bg {
    transform: rotate(12deg) translate3d(-2px, -2px, 2px);
    opacity: 1;
  }

  .glass-front {
    position: absolute;
    top: 0;
    left: 0;
    width: 100%;
    height: 100%;
    border-radius: 10px;
    background: hsla(0, 0%, 100%, 0.12);
    display: flex;
    align-items: center;
    justify-content: center;
    backdrop-filter: blur(8px);
    -webkit-backdrop-filter: blur(8px);
    transition: opacity 0.3s cubic-bezier(0.83, 0, 0.17, 1),
                transform 0.3s cubic-bezier(0.83, 0, 0.17, 1);
    transform-origin: 80% 50%;
    will-change: transform;
    box-shadow: 0 0 0 1px hsla(0, 0%, 100%, 0.2) inset;
  }

  .glass-btn:hover .glass-front,
  .glass-btn.active .glass-front {
    transform: translate3d(0, 0, 1.5em);
    background: hsla(0, 0%, 100%, 0.18);
  }

  .glass-btn.active .glass-bg {
    opacity: 1;
    box-shadow: 0.3em -0.3em 0.75em hsla(223, 10%, 10%, 0.25);
  }

  .badge {
    position: absolute;
    top: -4px;
    right: -4px;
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
    z-index: 2;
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

  .header-actions {
    display: flex;
    align-items: center;
    gap: 2px;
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

  .create-inline {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 3px 8px;
    border-bottom: 1px solid var(--border-color);
  }

  .create-icon {
    font-size: 12px;
    flex-shrink: 0;
  }

  .create-input {
    flex: 1;
    padding: 2px 6px;
    border: 1px solid var(--accent);
    border-radius: 3px;
    background: var(--bg-primary);
    color: var(--text-primary);
    font-size: 12px;
    font-family: var(--font-sans);
    outline: none;
  }
</style>
