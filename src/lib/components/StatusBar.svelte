<script lang="ts">
  import { editorState } from '$lib/stores/editor.svelte';
  import { vaultState } from '$lib/stores/vault.svelte';
</script>

<footer class="statusbar">
  <div class="statusbar-left">
    <span class="status-item">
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
</style>
