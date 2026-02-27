<script lang="ts">
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import TitleBar from '$lib/components/TitleBar.svelte';
  import Sidebar from '$lib/components/Sidebar.svelte';
  import Editor from '$lib/components/Editor.svelte';
  import StatusBar from '$lib/components/StatusBar.svelte';
  import CommandPalette from '$lib/components/CommandPalette.svelte';
  import { themeState, toggleTheme } from '$lib/stores/theme.svelte';
  import { editorState, closeTab, switchTab, cycleViewMode, closeDiff } from '$lib/stores/editor.svelte';
  import { vaultState, type FileEntry } from '$lib/stores/vault.svelte';
  import { refreshGitStatus, refreshGitLog, gitState } from '$lib/stores/git.svelte';
  import { saveSession, restoreSession } from '$lib/stores/session.svelte';
  import { loadSettings, getSyncMs, syncState } from '$lib/stores/settings.svelte';

  let editor: Editor;
  let sidebar: Sidebar;
  let paletteOpen = $state(false);

  function toggleSidebar() {
    editorState.sidebarCollapsed = !editorState.sidebarCollapsed;
  }

  async function handleFileSelect(path: string, name: string, lineNumber?: number) {
    try {
      const content: string = await invoke('read_file', { filePath: path });
      editor.loadContent(content, path, name, lineNumber);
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

  function handleTabSwitch(index: number) {
    editor.handleTabSwitchFromPage(index);
  }

  async function loadVaultByPath(vaultPath: string) {
    try {
      const files: FileEntry[] = await invoke('list_vault_files', { vaultPath });
      const name = vaultPath.split(/[/\\]/).pop() || vaultPath;
      vaultState.path = vaultPath;
      vaultState.name = name;
      vaultState.files = files;
      refreshGitStatus();
      refreshGitLog();
    } catch (e) {
      console.error('Failed to load vault:', e);
    }
  }

  async function doRestoreSession() {
    const session = await restoreSession();
    if (!session) return;
    if (session.vaultPath) {
      await loadVaultByPath(session.vaultPath);
    }
    editorState.viewMode = session.viewMode ?? 'edit';
    editorState.sidebarCollapsed = session.sidebarCollapsed ?? false;
    editorState.livePreview = session.livePreview ?? true;

    for (const tab of session.tabs) {
      try {
        const content: string = await invoke('read_file', { filePath: tab.path });
        editor.loadContent(content, tab.path, tab.name);
      } catch {
        // File no longer exists
      }
    }
    if (session.activeTabIndex >= 0 && session.activeTabIndex < editorState.tabs.length) {
      switchTab(session.activeTabIndex);
      handleTabSwitch(session.activeTabIndex);
    }
  }

  onMount(() => {
    loadSettings();

    function onKeydown(e: KeyboardEvent) {
      if ((e.ctrlKey || e.metaKey) && e.key === 'p') {
        e.preventDefault();
        paletteOpen = !paletteOpen;
      }
      if ((e.ctrlKey || e.metaKey) && e.shiftKey && e.key === 'I') {
        e.preventDefault();
      }
      if ((e.ctrlKey || e.metaKey) && e.shiftKey && e.key === 'V') {
        e.preventDefault();
        cycleViewMode();
      }
      if ((e.ctrlKey || e.metaKey) && e.shiftKey && e.key === 'F') {
        e.preventDefault();
        sidebar.showSearch();
      }
      if ((e.ctrlKey || e.metaKey) && e.key === 'b') {
        e.preventDefault();
        toggleSidebar();
      }
      if (e.altKey && e.key === 'ArrowLeft') {
        e.preventDefault();
        editor.goBack();
      }
      if (e.key === 'Escape' && editorState.diffOpen) {
        e.preventDefault();
        closeDiff();
      }
      if ((e.ctrlKey || e.metaKey) && e.key === 'w') {
        e.preventDefault();
        if (editorState.activeTabIndex >= 0) {
          const wasActive = editorState.activeTabIndex;
          closeTab(wasActive);
          if (editorState.activeTabIndex >= 0) {
            handleTabSwitch(editorState.activeTabIndex);
          } else {
            editor.showWelcome();
          }
        }
      }
    }
    window.addEventListener('keydown', onKeydown);

    // Restore session (fire-and-forget)
    doRestoreSession();

    return () => window.removeEventListener('keydown', onKeydown);
  });

  // Save session on relevant state changes (debounced inside saveSession)
  $effect(() => {
    // Access reactive values to track them
    void editorState.tabs.length;
    void editorState.activeTabIndex;
    void editorState.viewMode;
    void editorState.sidebarCollapsed;
    void editorState.livePreview;
    void vaultState.path;
    saveSession(vaultState.path);
  });

  // Auto-sync timer
  $effect(() => {
    const ms = getSyncMs();
    const hasRemote = gitState.info.is_repo && gitState.info.has_remote;
    const vault = vaultState.path;

    if (ms <= 0 || !hasRemote || !vault) return;

    const timer = setInterval(async () => {
      syncState.status = 'syncing';
      try {
        await invoke('git_sync', { vaultPath: vault });
        syncState.status = 'success';
        syncState.lastSyncTime = new Date();
        refreshGitStatus();
        refreshGitLog();
      } catch {
        syncState.status = 'error';
      }
      setTimeout(() => {
        if (syncState.status !== 'syncing') syncState.status = 'idle';
      }, 3000);
    }, ms);

    return () => clearInterval(timer);
  });
</script>

<div class="app-layout" class:sidebar-collapsed={editorState.sidebarCollapsed} data-theme={themeState.theme}>
  <TitleBar />
  <Sidebar bind:this={sidebar} onFileSelect={handleFileSelect} collapsed={editorState.sidebarCollapsed} onToggleCollapse={toggleSidebar} />
  {#if editorState.sidebarCollapsed}
    <button class="sidebar-expand-btn" onclick={toggleSidebar} title="Expand Sidebar (Ctrl+B)">
      <svg width="16" height="16" viewBox="0 0 16 16" fill="none">
        <path d="M6 3l5 5-5 5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>
      </svg>
    </button>
  {/if}
  <Editor bind:this={editor} />
  <StatusBar />
  <CommandPalette
    bind:open={paletteOpen}
    onFileSelect={handleFileSelect}
    onOpenVault={handleOpenVault}
    onToggleTheme={toggleTheme}
    onShowGit={handleShowGit}
    onShowSearch={() => sidebar.showSearch()}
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
    transition: grid-template-columns 0.2s ease;
  }

  .app-layout.sidebar-collapsed {
    grid-template-columns: 0 1fr;
  }

  .sidebar-expand-btn {
    position: fixed;
    left: 0;
    top: 50%;
    transform: translateY(-50%);
    z-index: 50;
    width: 20px;
    height: 48px;
    border: none;
    border-radius: 0 6px 6px 0;
    background: var(--bg-secondary);
    border-right: 1px solid var(--border-color);
    border-top: 1px solid var(--border-color);
    border-bottom: 1px solid var(--border-color);
    color: var(--text-muted);
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
    opacity: 0;
    transition: opacity 0.2s ease, background 0.15s ease;
  }

  .app-layout.sidebar-collapsed:hover .sidebar-expand-btn,
  .sidebar-expand-btn:hover {
    opacity: 1;
  }

  .sidebar-expand-btn:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
  }
</style>
