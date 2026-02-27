<script lang="ts">
  import { editorState } from '$lib/stores/editor.svelte';
  import { vaultState } from '$lib/stores/vault.svelte';
  import { gitState } from '$lib/stores/git.svelte';
</script>

<footer class="statusbar">
  <div class="statusbar-left">
    {#if gitState.info.is_repo && gitState.info.branch}
      <span class="status-item git-branch">
        <svg width="12" height="12" viewBox="0 0 16 16" fill="currentColor">
          <path d="M9.5 3.25a2.25 2.25 0 1 1 3 2.122V6A2.5 2.5 0 0 1 10 8.5H6a1 1 0 0 0-1 1v1.128a2.251 2.251 0 1 1-1.5 0V5.372a2.25 2.25 0 1 1 1.5 0v1.836A2.493 2.493 0 0 1 6 7h4a1 1 0 0 0 1-1v-.628A2.25 2.25 0 0 1 9.5 3.25Z"/>
        </svg>
        {gitState.info.branch}{#if gitState.info.ahead > 0} ↑{gitState.info.ahead}{/if}{#if gitState.info.behind > 0} ↓{gitState.info.behind}{/if}
      </span>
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
    <span class="status-item">Ln {editorState.line}, Col {editorState.col}</span>
    <span class="status-item">UTF-8</span>
    <span class="status-item">Markdown</span>
  </div>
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
  }

  .git-branch svg {
    flex-shrink: 0;
  }
</style>
