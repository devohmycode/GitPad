<script lang="ts">
  import { editorState, closeTab, switchTab } from '$lib/stores/editor.svelte';

  let { onTabSwitch, onAllClosed }: {
    onTabSwitch: (index: number) => void;
    onAllClosed?: () => void;
  } = $props();

  // Drag-and-drop state
  let dragIndex = $state(-1);
  let dragOverIndex = $state(-1);
  let dragDirection = $state<'left' | 'right' | null>(null);

  function handleClose(e: MouseEvent, index: number) {
    e.stopPropagation();
    const wasActive = index === editorState.activeTabIndex;
    closeTab(index);
    if (editorState.tabs.length === 0) {
      onAllClosed?.();
    } else if (wasActive && editorState.activeTabIndex >= 0) {
      onTabSwitch(editorState.activeTabIndex);
    }
  }

  function handleClick(index: number) {
    if (index !== editorState.activeTabIndex) {
      switchTab(index);
      onTabSwitch(index);
    }
  }

  function handleDragStart(e: DragEvent, index: number) {
    dragIndex = index;
    if (e.dataTransfer) {
      e.dataTransfer.effectAllowed = 'move';
      e.dataTransfer.setData('text/plain', String(index));
    }
  }

  function handleDragOver(e: DragEvent, index: number) {
    e.preventDefault();
    if (dragIndex < 0 || dragIndex === index) {
      dragOverIndex = -1;
      dragDirection = null;
      return;
    }
    dragOverIndex = index;
    dragDirection = dragIndex < index ? 'right' : 'left';
    if (e.dataTransfer) e.dataTransfer.dropEffect = 'move';
  }

  function handleDrop(e: DragEvent, index: number) {
    e.preventDefault();
    if (dragIndex < 0 || dragIndex === index) return;

    const from = dragIndex;
    const to = index;
    const [tab] = editorState.tabs.splice(from, 1);
    editorState.tabs.splice(to, 0, tab);

    // Update activeTabIndex to follow the active tab
    if (editorState.activeTabIndex === from) {
      editorState.activeTabIndex = to;
    } else if (from < editorState.activeTabIndex && to >= editorState.activeTabIndex) {
      editorState.activeTabIndex--;
    } else if (from > editorState.activeTabIndex && to <= editorState.activeTabIndex) {
      editorState.activeTabIndex++;
    }

    resetDrag();
  }

  function handleDragEnd() {
    resetDrag();
  }

  function resetDrag() {
    dragIndex = -1;
    dragOverIndex = -1;
    dragDirection = null;
  }
</script>

{#if editorState.tabs.length > 0}
  <div class="tabbar">
    {#each editorState.tabs as tab, i (tab.path)}
      <button
        class="tab"
        class:active={i === editorState.activeTabIndex}
        class:dragging={i === dragIndex}
        class:drag-over-left={i === dragOverIndex && dragDirection === 'left'}
        class:drag-over-right={i === dragOverIndex && dragDirection === 'right'}
        onclick={() => handleClick(i)}
        draggable="true"
        ondragstart={(e) => handleDragStart(e, i)}
        ondragover={(e) => handleDragOver(e, i)}
        ondrop={(e) => handleDrop(e, i)}
        ondragend={handleDragEnd}
        title={tab.path}
      >
        <span class="tab-name">{tab.name}{tab.dirty ? ' •' : ''}</span>
        <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
        <span class="tab-close" onclick={(e) => handleClose(e, i)}>×</span>
      </button>
    {/each}
  </div>
{/if}

<style>
  .tabbar {
    display: flex;
    background: var(--bg-secondary);
    overflow-x: auto;
    overflow-y: hidden;
    flex-shrink: 0;
    height: 32px;
  }

  .tabbar::-webkit-scrollbar {
    height: 0;
  }

  .tab {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 0 12px;
    height: 32px;
    border: none;
    border-right: 1px solid var(--border-color);
    background: var(--bg-secondary);
    color: var(--text-muted);
    font-size: 12px;
    font-family: var(--font-sans);
    cursor: pointer;
    white-space: nowrap;
    flex-shrink: 0;
    transition: border-color 0.15s;
  }

  .tab:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .tab.active {
    background: var(--bg-primary);
    color: var(--text-primary);
    border-bottom: 1px solid var(--bg-primary);
    margin-bottom: -1px;
  }

  .tab.dragging {
    opacity: 0.4;
  }

  .tab.drag-over-left {
    border-left: 2px solid var(--accent);
  }

  .tab.drag-over-right {
    border-right: 2px solid var(--accent);
  }

  .tab-name {
    max-width: 150px;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .tab-close {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 16px;
    height: 16px;
    border-radius: 3px;
    font-size: 14px;
    line-height: 1;
    opacity: 0;
  }

  .tab:hover .tab-close {
    opacity: 0.6;
  }

  .tab-close:hover {
    opacity: 1 !important;
    background: var(--bg-surface);
  }
</style>
