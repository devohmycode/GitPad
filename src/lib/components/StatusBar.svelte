<script lang="ts">
  import { editorState } from '$lib/stores/editor.svelte';
  import { vaultState } from '$lib/stores/vault.svelte';
  import {
    gitState,
    listBranches,
    checkoutBranch,
    createBranch,
    refreshGitStatus,
    refreshGitLog,
    type BranchInfo,
  } from '$lib/stores/git.svelte';
  import {
    settingsState,
    setSyncInterval,
    syncState,
    syncIntervalLabels,
    type SyncInterval,
  } from '$lib/stores/settings.svelte';

  let pickerOpen = $state(false);
  let branches = $state<BranchInfo[]>([]);
  let filter = $state('');
  let filterInput: HTMLInputElement;
  let syncDropdownOpen = $state(false);

  const filtered = $derived(
    filter
      ? branches.filter((b) => b.name.toLowerCase().includes(filter.toLowerCase()))
      : branches,
  );

  const syncIntervals: SyncInterval[] = ['off', '1min', '5min', '15min', '30min'];

  async function openPicker() {
    branches = await listBranches();
    filter = '';
    pickerOpen = true;
    requestAnimationFrame(() => filterInput?.focus());
  }

  function closePicker() {
    pickerOpen = false;
  }

  async function selectBranch(name: string) {
    closePicker();
    await checkoutBranch(name);
    refreshGitStatus();
    refreshGitLog();
  }

  async function handleCreate() {
    const name = filter.trim();
    if (!name) return;
    closePicker();
    await createBranch(name);
    await checkoutBranch(name);
    refreshGitStatus();
    refreshGitLog();
  }

  function handlePickerKey(e: KeyboardEvent) {
    if (e.key === 'Escape') closePicker();
    if (e.key === 'Enter') {
      const exact = branches.some((b) => b.name === filter.trim());
      if (exact) {
        selectBranch(filter.trim());
      } else if (filtered.length > 0 && !filter.trim()) {
        selectBranch(filtered[0].name);
      } else if (filter.trim()) {
        handleCreate();
      }
    }
  }

  function syncStatusColor(): string {
    if (syncState.status === 'syncing') return 'var(--accent)';
    if (syncState.status === 'success') return 'var(--git-added)';
    if (syncState.status === 'error') return 'var(--git-deleted)';
    return 'var(--text-muted)';
  }
</script>

<footer class="statusbar">
  <div class="statusbar-left">
    {#if gitState.info.is_repo && gitState.info.branch}
      <button class="status-item git-branch" onclick={openPicker}>
        <svg width="12" height="12" viewBox="0 0 16 16" fill="currentColor">
          <path d="M9.5 3.25a2.25 2.25 0 1 1 3 2.122V6A2.5 2.5 0 0 1 10 8.5H6a1 1 0 0 0-1 1v1.128a2.251 2.251 0 1 1-1.5 0V5.372a2.25 2.25 0 1 1 1.5 0v1.836A2.493 2.493 0 0 1 6 7h4a1 1 0 0 0 1-1v-.628A2.25 2.25 0 0 1 9.5 3.25Z"/>
        </svg>
        {gitState.info.branch}{#if gitState.info.ahead > 0} ↑{gitState.info.ahead}{/if}{#if gitState.info.behind > 0} ↓{gitState.info.behind}{/if}
      </button>
    {/if}
    <span class="status-item" class:separator={gitState.info.is_repo}>
      {#if editorState.currentFileName}
        {editorState.currentFileName}{editorState.dirty ? ' •' : ''}
      {:else}
        No file open
      {/if}
    </span>
    {#if vaultState.name}
      <span class="status-item separator">{vaultState.name}</span>
    {/if}
    <span class="status-item separator">{editorState.lines} lines</span>
  </div>
  <div class="statusbar-right">
    {#if gitState.info.is_repo && gitState.info.has_remote}
      <button
        class="status-item sync-indicator"
        style="color: {syncStatusColor()}"
        onclick={() => { syncDropdownOpen = !syncDropdownOpen; }}
        title="Auto-sync: {syncIntervalLabels[settingsState.syncInterval]}{syncState.lastSyncTime ? ` | Last: ${syncState.lastSyncTime.toLocaleTimeString()}` : ''}"
      >
        <svg
          width="12"
          height="12"
          viewBox="0 0 16 16"
          fill="none"
          class:spinning={syncState.status === 'syncing'}
        >
          <path d="M13.5 8a5.5 5.5 0 1 1-1.3-3.5" stroke="currentColor" stroke-width="1.4"/>
          <path d="M13.5 2v3h-3" stroke="currentColor" stroke-width="1.4"/>
        </svg>
        {syncIntervalLabels[settingsState.syncInterval]}
      </button>
    {/if}
    <span class="status-item">Ln {editorState.line}, Col {editorState.col}</span>
    <span class="status-item">UTF-8</span>
    <span class="status-item">Markdown</span>
  </div>

  {#if pickerOpen}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="picker-backdrop" onclick={closePicker}></div>
    <div class="branch-picker">
      <input
        class="picker-input"
        bind:this={filterInput}
        bind:value={filter}
        placeholder="Switch branch..."
        onkeydown={handlePickerKey}
      />
      <div class="picker-list">
        {#each filtered as branch (branch.name)}
          <button
            class="picker-item"
            class:current={branch.is_current}
            onclick={() => selectBranch(branch.name)}
          >
            {branch.name}
            {#if branch.is_current}<span class="current-badge">current</span>{/if}
          </button>
        {/each}
        {#if filter.trim() && !branches.some((b) => b.name === filter.trim())}
          <button class="picker-item picker-create" onclick={handleCreate}>
            + Create branch "{filter.trim()}"
          </button>
        {/if}
      </div>
    </div>
  {/if}

  {#if syncDropdownOpen}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="picker-backdrop" onclick={() => { syncDropdownOpen = false; }}></div>
    <div class="sync-dropdown">
      <div class="sync-dropdown-title">Auto-sync interval</div>
      {#each syncIntervals as interval (interval)}
        <button
          class="picker-item"
          class:current={settingsState.syncInterval === interval}
          onclick={() => { setSyncInterval(interval); syncDropdownOpen = false; }}
        >
          {syncIntervalLabels[interval]}
          {#if settingsState.syncInterval === interval}<span class="current-badge">active</span>{/if}
        </button>
      {/each}
    </div>
  {/if}
</footer>

<style>
  .statusbar {
    grid-area: statusbar;
    display: flex;
    align-items: center;
    justify-content: space-between;
    background: var(--bg-secondary);
    border-top: 1px solid var(--border-color);
    padding: 0 12px;
    height: var(--statusbar-height);
    font-size: 12px;
    color: var(--text-muted);
  }

  .statusbar-left,
  .statusbar-right {
    display: flex;
    align-items: center;
    gap: 16px;
  }

  .status-item {
    white-space: nowrap;
  }

  .separator {
    padding-left: 16px;
    border-left: 1px solid var(--border-color);
  }

  .git-branch {
    display: flex;
    align-items: center;
    gap: 4px;
    color: var(--accent);
    background: none;
    border: none;
    padding: 2px 6px;
    border-radius: 4px;
    font: inherit;
    font-size: 12px;
    cursor: pointer;
  }

  .git-branch svg {
    flex-shrink: 0;
  }

  .git-branch:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .sync-indicator {
    display: flex;
    align-items: center;
    gap: 4px;
    background: none;
    border: none;
    padding: 2px 6px;
    border-radius: 4px;
    font: inherit;
    font-size: 12px;
    cursor: pointer;
  }

  .sync-indicator:hover {
    background: var(--bg-hover);
  }

  .sync-indicator svg.spinning {
    animation: spin 1s linear infinite;
  }

  @keyframes spin {
    from { transform: rotate(0deg); }
    to { transform: rotate(360deg); }
  }

  .picker-backdrop {
    position: fixed;
    inset: 0;
    z-index: 999;
  }

  .branch-picker {
    position: absolute;
    bottom: calc(var(--statusbar-height) + 4px);
    left: 8px;
    width: 260px;
    background: var(--bg-secondary);
    border: 1px solid var(--border-color);
    border-radius: 8px;
    box-shadow: 0 -4px 20px rgba(0, 0, 0, 0.25);
    z-index: 1000;
    overflow: hidden;
  }

  .sync-dropdown {
    position: absolute;
    bottom: calc(var(--statusbar-height) + 4px);
    right: 8px;
    width: 200px;
    background: var(--bg-secondary);
    border: 1px solid var(--border-color);
    border-radius: 8px;
    box-shadow: 0 -4px 20px rgba(0, 0, 0, 0.25);
    z-index: 1000;
    overflow: hidden;
  }

  .sync-dropdown-title {
    padding: 8px 12px 4px;
    font-size: 10px;
    font-weight: 600;
    letter-spacing: 0.3px;
    color: var(--text-muted);
    text-transform: uppercase;
  }

  .picker-input {
    width: 100%;
    padding: 8px 12px;
    border: none;
    border-bottom: 1px solid var(--border-color);
    background: var(--bg-primary);
    color: var(--text-primary);
    font-size: 12px;
    font-family: var(--font-sans);
    outline: none;
  }

  .picker-input::placeholder {
    color: var(--text-muted);
  }

  .picker-list {
    max-height: 200px;
    overflow-y: auto;
    padding: 4px 0;
  }

  .picker-list::-webkit-scrollbar {
    width: 6px;
  }

  .picker-list::-webkit-scrollbar-thumb {
    background: var(--bg-hover);
    border-radius: 3px;
  }

  .picker-item {
    display: flex;
    align-items: center;
    gap: 8px;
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

  .picker-item:hover {
    background: var(--accent);
    color: var(--bg-primary);
  }

  .picker-item.current {
    color: var(--accent);
  }

  .picker-item:hover .current-badge {
    color: var(--bg-primary);
    opacity: 0.7;
  }

  .current-badge {
    font-size: 10px;
    color: var(--text-muted);
    margin-left: auto;
  }

  .picker-create {
    color: var(--accent);
    font-style: italic;
  }
</style>
