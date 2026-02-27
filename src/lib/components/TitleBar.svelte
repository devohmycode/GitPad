<script lang="ts">
  import { onMount } from 'svelte';

  type WindowControls = { minimize: () => void; toggleMaximize: () => void; close: () => void };
  let appWindow = $state<WindowControls | null>(null);

  onMount(async () => {
    try {
      const { getCurrentWindow } = await import('@tauri-apps/api/window');
      appWindow = getCurrentWindow();
    } catch {
      // Not running in Tauri (e.g. browser dev mode)
    }
  });
</script>

<header class="titlebar" data-tauri-drag-region>
  <div class="titlebar-title" data-tauri-drag-region>
    <span class="titlebar-icon">G</span>
    <span>GitPad</span>
  </div>
  <div class="titlebar-controls">
    <button class="control-btn" onclick={() => appWindow?.minimize()} title="Minimize">
      <svg width="10" height="10" viewBox="0 0 10 10">
        <path fill="currentColor" d="M0 5h10v1H0z" />
      </svg>
    </button>
    <button class="control-btn" onclick={() => appWindow?.toggleMaximize()} title="Maximize">
      <svg width="10" height="10" viewBox="0 0 10 10">
        <path fill="none" stroke="currentColor" stroke-width="1" d="M0.5 0.5h9v9h-9z" />
      </svg>
    </button>
    <button class="control-btn control-close" onclick={() => appWindow?.close()} title="Close">
      <svg width="10" height="10" viewBox="0 0 10 10">
        <path fill="currentColor" d="M1 0L0 1l4 4-4 4 1 1 4-4 4 4 1-1-4-4 4-4-1-1-4 4z" />
      </svg>
    </button>
  </div>
</header>

<style>
  .titlebar {
    grid-area: titlebar;
    display: flex;
    align-items: center;
    justify-content: space-between;
    background: var(--bg-secondary);
    border-bottom: 1px solid var(--border-color);
    padding: 0 8px;
    height: var(--titlebar-height);
  }

  .titlebar-title {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 13px;
    color: var(--text-secondary);
  }

  .titlebar-icon {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 22px;
    height: 22px;
    background: var(--accent);
    color: var(--bg-primary);
    border-radius: 4px;
    font-weight: 700;
    font-size: 12px;
  }

  .titlebar-controls {
    display: flex;
    app-region: no-drag;
  }

  .control-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 46px;
    height: var(--titlebar-height);
    border: none;
    background: transparent;
    color: var(--text-secondary);
    cursor: pointer;
  }

  .control-btn:hover {
    background: var(--bg-hover);
  }

  .control-close:hover {
    background: #e81123;
    color: white;
  }
</style>
