<script lang="ts">
</script>

<aside class="sidebar">
  <div class="sidebar-header">
    <span class="sidebar-label">EXPLORER</span>
  </div>
  <div class="sidebar-content">
    <p class="sidebar-empty">Open a vault to get started</p>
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
    padding: 8px 16px;
    height: 36px;
    flex-shrink: 0;
  }

  .sidebar-label {
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.5px;
    color: var(--text-muted);
  }

  .sidebar-content {
    flex: 1;
    overflow-y: auto;
    padding: 8px;
  }

  .sidebar-empty {
    font-size: 12px;
    color: var(--text-muted);
    text-align: center;
    padding: 24px 16px;
  }
</style>
