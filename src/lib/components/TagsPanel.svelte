<script lang="ts">
  import { metadataState, refreshVaultTags } from '$lib/stores/metadata.svelte';
  import { vaultState } from '$lib/stores/vault.svelte';

  let {
    onFileSelect,
  }: {
    onFileSelect: (path: string, name: string) => void;
  } = $props();

  let filter = $state('');
  let expandedTag = $state<string | null>(null);

  // Refresh tags when vault changes
  $effect(() => {
    if (vaultState.path) {
      refreshVaultTags();
    }
  });

  const filteredTags = $derived(
    metadataState.tags.filter((t) =>
      t.name.toLowerCase().includes(filter.toLowerCase())
    )
  );

  function toggleTag(tagName: string) {
    expandedTag = expandedTag === tagName ? null : tagName;
  }

  function handleFileClick(filePath: string) {
    const name = filePath.split(/[/\\]/).pop() || filePath;
    onFileSelect(filePath, name);
  }
</script>

<div class="tags-panel">
  <div class="tags-search">
    <input
      class="tags-input"
      bind:value={filter}
      placeholder="Filter tags..."
      type="text"
    />
  </div>

  <div class="tags-list">
    {#if metadataState.loading}
      <div class="tags-empty">Loading...</div>
    {:else if filteredTags.length === 0}
      <div class="tags-empty">{filter ? 'No matching tags' : 'No tags found'}</div>
    {:else}
      {#each filteredTags as tag (tag.name)}
        <div class="tag-group">
          <button class="tag-item" onclick={() => toggleTag(tag.name)}>
            <span class="tag-expand">{expandedTag === tag.name ? '▾' : '▸'}</span>
            <span class="tag-badge">#{tag.name}</span>
            <span class="tag-count">{tag.count}</span>
          </button>
          {#if expandedTag === tag.name}
            <div class="tag-files">
              {#each tag.files as filePath (filePath)}
                <button class="tag-file" onclick={() => handleFileClick(filePath)}>
                  {filePath.split(/[/\\]/).pop()}
                </button>
              {/each}
            </div>
          {/if}
        </div>
      {/each}
    {/if}
  </div>
</div>

<style>
  .tags-panel {
    display: flex;
    flex-direction: column;
    height: 100%;
    overflow: hidden;
  }

  .tags-search {
    padding: 8px;
    border-bottom: 1px solid var(--border-color);
  }

  .tags-input {
    width: 100%;
    padding: 4px 8px;
    border: 1px solid var(--border-color);
    border-radius: 4px;
    background: var(--bg-primary);
    color: var(--text-primary);
    font-size: 12px;
    font-family: var(--font-sans);
    outline: none;
  }

  .tags-input:focus {
    border-color: var(--accent);
  }

  .tags-input::placeholder {
    color: var(--text-muted);
  }

  .tags-list {
    flex: 1;
    overflow-y: auto;
  }

  .tags-list::-webkit-scrollbar {
    width: 6px;
  }

  .tags-list::-webkit-scrollbar-thumb {
    background: var(--bg-hover);
    border-radius: 3px;
  }

  .tags-empty {
    padding: 16px 12px;
    font-size: 12px;
    color: var(--text-muted);
    text-align: center;
  }

  .tag-group {
    border-bottom: 1px solid var(--border-color);
  }

  .tag-item {
    display: flex;
    align-items: center;
    gap: 6px;
    width: 100%;
    padding: 6px 12px;
    border: none;
    background: transparent;
    color: var(--text-primary);
    font-size: 12px;
    cursor: pointer;
    text-align: left;
    font-family: var(--font-sans);
  }

  .tag-item:hover {
    background: var(--bg-hover);
  }

  .tag-expand {
    font-size: 10px;
    color: var(--text-muted);
    width: 12px;
    flex-shrink: 0;
  }

  .tag-badge {
    color: var(--accent);
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    flex: 1;
  }

  .tag-count {
    font-size: 10px;
    padding: 1px 5px;
    border-radius: 8px;
    background: var(--bg-hover);
    color: var(--text-muted);
    flex-shrink: 0;
  }

  .tag-files {
    padding: 2px 0 4px 30px;
  }

  .tag-file {
    display: block;
    width: 100%;
    padding: 3px 8px;
    border: none;
    background: transparent;
    color: var(--text-secondary);
    font-size: 11px;
    cursor: pointer;
    text-align: left;
    font-family: var(--font-sans);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .tag-file:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
  }
</style>
