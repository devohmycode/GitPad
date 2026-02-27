<script lang="ts">
</script>

<footer class="statusbar">
  <div class="statusbar-left">
    <span class="status-item">No file open</span>
  </div>
  <div class="statusbar-right">
    <span class="status-item">Ln 1, Col 1</span>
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
</style>
