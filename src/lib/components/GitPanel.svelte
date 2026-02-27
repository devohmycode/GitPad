<script lang="ts">
  import {
    gitState,
    gitStage,
    gitUnstage,
    gitCommit,
    gitInit,
    gitPush,
    gitPull,
    refreshGitStatus,
    refreshGitLog,
    type GitFileStatus,
  } from '$lib/stores/git.svelte';
  import { vaultState } from '$lib/stores/vault.svelte';

  let commitMessage = $state('');
  let committing = $state(false);
  let pushing = $state(false);
  let pulling = $state(false);
  let error = $state('');

  interface ChangeEntry {
    path: string;
    name: string;
    status: GitFileStatus;
    staged: boolean;
  }

  const changes = $derived.by(() => {
    const entries: ChangeEntry[] = [];
    for (const [path, status] of Object.entries(gitState.files)) {
      if (status === 'Ignored') continue;
      const name = path.split('/').pop() || path;
      const staged = status === 'Staged' || status === 'StagedModified' || status === 'StagedDeleted' || status === 'StagedRenamed';
      entries.push({ path, name, status, staged });
    }
    return entries;
  });

  const stagedChanges = $derived(changes.filter((c) => c.staged));
  const unstagedChanges = $derived(changes.filter((c) => !c.staged));

  function statusLabel(status: GitFileStatus): string {
    const labels: Record<string, string> = {
      Modified: 'M',
      Added: 'A',
      Deleted: 'D',
      Renamed: 'R',
      Untracked: 'U',
      Conflicted: '!',
      Staged: 'A',
      StagedModified: 'M',
      StagedDeleted: 'D',
      StagedRenamed: 'R',
    };
    return labels[status] ?? '?';
  }

  function statusColor(status: GitFileStatus): string {
    if (status === 'Modified' || status === 'StagedModified') return 'var(--git-modified)';
    if (status === 'Added' || status === 'Staged') return 'var(--git-added)';
    if (status === 'Deleted' || status === 'StagedDeleted') return 'var(--git-deleted)';
    if (status === 'Renamed' || status === 'StagedRenamed') return 'var(--git-renamed)';
    if (status === 'Untracked') return 'var(--git-untracked)';
    if (status === 'Conflicted') return 'var(--git-conflicted)';
    return 'var(--text-muted)';
  }

  async function handleStage(path: string) {
    await gitStage([path]);
  }

  async function handleUnstage(path: string) {
    await gitUnstage([path]);
  }

  async function handleStageAll() {
    const paths = unstagedChanges.map((c) => c.path);
    if (paths.length > 0) await gitStage(paths);
  }

  async function handleUnstageAll() {
    const paths = stagedChanges.map((c) => c.path);
    if (paths.length > 0) await gitUnstage(paths);
  }

  async function handleCommit() {
    if (!commitMessage.trim()) return;
    committing = true;
    error = '';
    try {
      await gitCommit(commitMessage.trim());
      commitMessage = '';
    } catch (e) {
      error = String(e);
    } finally {
      committing = false;
    }
  }

  async function handleInit() {
    await gitInit();
  }

  async function handlePush() {
    pushing = true;
    error = '';
    try {
      await gitPush();
    } catch (e) {
      error = String(e);
    } finally {
      pushing = false;
    }
  }

  async function handlePull() {
    pulling = true;
    error = '';
    try {
      await gitPull();
    } catch (e) {
      error = String(e);
    } finally {
      pulling = false;
    }
  }
</script>

<div class="git-panel">
  {#if !gitState.info.is_repo}
    <div class="git-empty">
      <p>Not a Git repository</p>
      {#if vaultState.path}
        <button class="init-btn" onclick={handleInit}>Initialize Repository</button>
      {/if}
    </div>
  {:else}
    {#if stagedChanges.length > 0}
      <div class="section">
        <div class="section-header">
          <span>Staged ({stagedChanges.length})</span>
          <button class="section-btn" onclick={handleUnstageAll} title="Unstage all">−</button>
        </div>
        {#each stagedChanges as change (change.path)}
          <div class="change-row">
            <span class="change-badge" style="color: {statusColor(change.status)}">{statusLabel(change.status)}</span>
            <span class="change-name">{change.name}</span>
            <button class="change-btn" onclick={() => handleUnstage(change.path)} title="Unstage">−</button>
          </div>
        {/each}
      </div>
    {/if}

    {#if unstagedChanges.length > 0}
      <div class="section">
        <div class="section-header">
          <span>Changes ({unstagedChanges.length})</span>
          <button class="section-btn" onclick={handleStageAll} title="Stage all">+</button>
        </div>
        {#each unstagedChanges as change (change.path)}
          <div class="change-row">
            <span class="change-badge" style="color: {statusColor(change.status)}">{statusLabel(change.status)}</span>
            <span class="change-name">{change.name}</span>
            <button class="change-btn" onclick={() => handleStage(change.path)} title="Stage">+</button>
          </div>
        {/each}
      </div>
    {/if}

    {#if changes.length === 0}
      <div class="git-empty">
        <p>No changes</p>
      </div>
    {/if}

    <div class="commit-area">
      <textarea
        class="commit-input"
        bind:value={commitMessage}
        placeholder="Commit message..."
        rows="3"
        onkeydown={(e) => {
          if ((e.ctrlKey || e.metaKey) && e.key === 'Enter') {
            e.preventDefault();
            handleCommit();
          }
        }}
      ></textarea>
      <div class="commit-actions">
        <button
          class="commit-btn"
          onclick={handleCommit}
          disabled={committing || !commitMessage.trim() || stagedChanges.length === 0}
        >
          {committing ? 'Committing...' : 'Commit'}
        </button>
        {#if gitState.info.has_remote}
          <button
            class="sync-btn"
            onclick={handlePull}
            disabled={pulling}
            title="Pull from origin"
          >
            {pulling ? '...' : '↓'}
          </button>
          <button
            class="sync-btn"
            onclick={handlePush}
            disabled={pushing}
            title="Push to origin"
          >
            {pushing ? '...' : '↑'}
          </button>
        {/if}
      </div>
      {#if error}
        <div class="commit-error">{error}</div>
      {/if}
    </div>

    {#if gitState.log.length > 0}
      <div class="section log-section">
        <div class="section-header">
          <span>Recent Commits</span>
        </div>
        {#each gitState.log.slice(0, 8) as entry (entry.id)}
          <div class="log-entry">
            <span class="log-hash">{entry.id}</span>
            <span class="log-msg">{entry.summary}</span>
          </div>
        {/each}
      </div>
    {/if}
  {/if}
</div>

<style>
  .git-panel {
    display: flex;
    flex-direction: column;
    gap: 0;
    height: 100%;
    overflow-y: auto;
  }

  .git-panel::-webkit-scrollbar {
    width: 6px;
  }

  .git-panel::-webkit-scrollbar-thumb {
    background: var(--bg-hover);
    border-radius: 3px;
  }

  .git-empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 12px;
    padding: 24px 16px;
  }

  .git-empty p {
    font-size: 12px;
    color: var(--text-muted);
  }

  .init-btn {
    padding: 6px 16px;
    border: 1px solid var(--border-color);
    border-radius: 4px;
    background: var(--bg-surface);
    color: var(--text-primary);
    font-size: 12px;
    cursor: pointer;
    font-family: var(--font-sans);
  }

  .init-btn:hover {
    background: var(--bg-hover);
    border-color: var(--accent);
  }

  .section {
    border-bottom: 1px solid var(--border-color);
  }

  .section-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 6px 12px;
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.3px;
    color: var(--text-muted);
    text-transform: uppercase;
  }

  .section-btn {
    width: 20px;
    height: 20px;
    display: flex;
    align-items: center;
    justify-content: center;
    border: none;
    background: transparent;
    color: var(--text-muted);
    cursor: pointer;
    border-radius: 3px;
    font-size: 14px;
    font-weight: 700;
  }

  .section-btn:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .change-row {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 3px 12px;
    font-size: 12px;
  }

  .change-row:hover {
    background: var(--bg-hover);
  }

  .change-badge {
    font-family: var(--font-mono);
    font-size: 10px;
    font-weight: 700;
    width: 16px;
    text-align: center;
    flex-shrink: 0;
  }

  .change-name {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--text-secondary);
  }

  .change-btn {
    width: 18px;
    height: 18px;
    display: flex;
    align-items: center;
    justify-content: center;
    border: none;
    background: transparent;
    color: var(--text-muted);
    cursor: pointer;
    border-radius: 3px;
    font-size: 14px;
    font-weight: 700;
    opacity: 0;
    flex-shrink: 0;
  }

  .change-row:hover .change-btn {
    opacity: 1;
  }

  .change-btn:hover {
    background: var(--bg-surface);
    color: var(--text-primary);
  }

  .commit-area {
    padding: 8px 12px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .commit-input {
    width: 100%;
    padding: 6px 8px;
    border: 1px solid var(--border-color);
    border-radius: 4px;
    background: var(--bg-primary);
    color: var(--text-primary);
    font-size: 12px;
    font-family: var(--font-sans);
    resize: vertical;
    outline: none;
  }

  .commit-input:focus {
    border-color: var(--accent);
  }

  .commit-input::placeholder {
    color: var(--text-muted);
  }

  .commit-actions {
    display: flex;
    gap: 4px;
  }

  .commit-btn {
    flex: 1;
    padding: 6px 12px;
    border: none;
    border-radius: 4px;
    background: var(--accent);
    color: var(--bg-primary);
    font-size: 12px;
    font-weight: 600;
    cursor: pointer;
    font-family: var(--font-sans);
  }

  .commit-btn:hover:not(:disabled) {
    opacity: 0.9;
  }

  .commit-btn:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }

  .sync-btn {
    width: 32px;
    border: 1px solid var(--border-color);
    border-radius: 4px;
    background: var(--bg-surface);
    color: var(--text-primary);
    font-size: 14px;
    font-weight: 700;
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .sync-btn:hover:not(:disabled) {
    background: var(--bg-hover);
    border-color: var(--accent);
  }

  .sync-btn:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }

  .commit-error {
    font-size: 11px;
    color: var(--git-deleted);
    padding: 4px 0;
  }

  .log-section {
    border-top: 1px solid var(--border-color);
    border-bottom: none;
  }

  .log-entry {
    display: flex;
    align-items: baseline;
    gap: 8px;
    padding: 3px 12px;
    font-size: 12px;
  }

  .log-hash {
    font-family: var(--font-mono);
    font-size: 11px;
    color: var(--accent);
    flex-shrink: 0;
  }

  .log-msg {
    color: var(--text-secondary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
