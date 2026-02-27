<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { vaultState } from '$lib/stores/vault.svelte';

  let {
    onFileSelect,
  }: {
    onFileSelect: (path: string, name: string, lineNumber?: number) => void;
  } = $props();

  let query = $state('');
  let replaceText = $state('');
  let caseSensitive = $state(false);
  let showReplace = $state(false);
  let searching = $state(false);
  let results = $state<SearchMatch[]>([]);
  let searchTimeout: ReturnType<typeof setTimeout> | null = null;

  interface SearchMatch {
    file_path: string;
    file_name: string;
    line_number: number;
    line_content: string;
    match_start: number;
    match_end: number;
    context_before: string;
    context_after: string;
    score: number;
  }

  interface GroupedResults {
    file_path: string;
    file_name: string;
    matches: SearchMatch[];
  }

  const grouped = $derived.by(() => {
    const map = new Map<string, GroupedResults>();
    for (const m of results) {
      if (!map.has(m.file_path)) {
        map.set(m.file_path, { file_path: m.file_path, file_name: m.file_name, matches: [] });
      }
      map.get(m.file_path)!.matches.push(m);
    }
    return Array.from(map.values());
  });

  $effect(() => {
    const q = query;
    if (searchTimeout) clearTimeout(searchTimeout);
    if (!q.trim() || !vaultState.path) {
      results = [];
      return;
    }
    searchTimeout = setTimeout(async () => {
      searching = true;
      try {
        results = await invoke('search_in_vault', {
          vaultPath: vaultState.path,
          query: q,
          caseSensitive,
        });
      } catch (e) {
        console.error('Search failed:', e);
        results = [];
      } finally {
        searching = false;
      }
    }, 300);
  });

  let selectedIndex = $state(-1);
  let showContext = $state(true);

  // Build a flat list of all matches for keyboard navigation
  const flatMatches = $derived(results);

  // Reset selection when results change
  $effect(() => {
    if (results.length > 0) {
      selectedIndex = 0;
    } else {
      selectedIndex = -1;
    }
  });

  function handleResultClick(match: SearchMatch) {
    onFileSelect(match.file_path, match.file_name, match.line_number);
  }

  function handleKeydown(e: KeyboardEvent) {
    if (flatMatches.length === 0) return;
    if (e.key === 'ArrowDown') {
      e.preventDefault();
      selectedIndex = Math.min(selectedIndex + 1, flatMatches.length - 1);
      scrollToSelected();
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      selectedIndex = Math.max(selectedIndex - 1, 0);
      scrollToSelected();
    } else if (e.key === 'Enter' && selectedIndex >= 0) {
      e.preventDefault();
      const match = flatMatches[selectedIndex];
      if (match) handleResultClick(match);
    }
  }

  function scrollToSelected() {
    const el = document.querySelector('.result-line.selected');
    el?.scrollIntoView({ block: 'nearest' });
  }

  function getMatchIndex(match: SearchMatch): number {
    return flatMatches.indexOf(match);
  }

  async function handleReplaceAll() {
    if (!query.trim() || !vaultState.path) return;
    const filePaths = [...new Set(results.map(r => r.file_path))];
    let totalReplaced = 0;
    for (const fp of filePaths) {
      try {
        const count: number = await invoke('replace_in_file', {
          filePath: fp,
          search: query,
          replace: replaceText,
          caseSensitive,
        });
        totalReplaced += count;
      } catch (e) {
        console.error('Replace failed:', e);
      }
    }
    // Re-search to update results
    if (query.trim()) {
      try {
        results = await invoke('search_in_vault', {
          vaultPath: vaultState.path,
          query,
          caseSensitive,
        });
      } catch {
        results = [];
      }
    }
  }

  function highlightMatch(line: string, start: number, end: number): string {
    const before = line.slice(0, start);
    const match = line.slice(start, end);
    const after = line.slice(end);
    return `${escapeHtml(before)}<mark>${escapeHtml(match)}</mark>${escapeHtml(after)}`;
  }

  function escapeHtml(s: string): string {
    return s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
  }
</script>

<div class="search-panel">
  <div class="search-inputs">
    <div class="input-row">
      <button
        class="toggle-replace"
        class:active={showReplace}
        onclick={() => showReplace = !showReplace}
        title="Toggle replace"
      >{showReplace ? '▾' : '▸'}</button>
      <input
        class="search-input"
        bind:value={query}
        placeholder="Search in files..."
        type="text"
        onkeydown={handleKeydown}
      />
      <button
        class="option-btn"
        class:active={caseSensitive}
        onclick={() => caseSensitive = !caseSensitive}
        title="Match case"
      >Aa</button>
    </div>
    {#if showReplace}
      <div class="input-row replace-row">
        <input
          class="search-input"
          bind:value={replaceText}
          placeholder="Replace..."
          type="text"
        />
        <button
          class="option-btn replace-all-btn"
          onclick={handleReplaceAll}
          disabled={!query.trim() || results.length === 0}
          title="Replace all"
        >All</button>
      </div>
    {/if}
  </div>

  <div class="search-results">
    {#if searching}
      <div class="search-status">Searching...</div>
    {:else if query.trim() && results.length === 0}
      <div class="search-status">No results</div>
    {:else if results.length > 0}
      <div class="search-status">{results.length} result{results.length !== 1 ? 's' : ''} in {grouped.length} file{grouped.length !== 1 ? 's' : ''}</div>
      {#each grouped as group (group.file_path)}
        <div class="result-group">
          <div class="result-file">{group.file_name} <span class="result-count">{group.matches.length}</span></div>
          {#each group.matches as match (match.file_path + ':' + match.line_number + ':' + match.match_start)}
            <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
            <div
              class="result-line"
              class:selected={getMatchIndex(match) === selectedIndex}
              onclick={() => handleResultClick(match)}
            >
              <span class="line-num">{match.line_number}</span>
              <div class="line-content-wrapper">
                {#if showContext && match.context_before}
                  <span class="context-line">{match.context_before}</span>
                {/if}
                <span class="line-text">{@html highlightMatch(match.line_content, match.match_start, match.match_end)}</span>
                {#if showContext && match.context_after}
                  <span class="context-line">{match.context_after}</span>
                {/if}
              </div>
            </div>
          {/each}
        </div>
      {/each}
    {/if}
  </div>
</div>

<style>
  .search-panel {
    display: flex;
    flex-direction: column;
    height: 100%;
    overflow: hidden;
  }

  .search-inputs {
    padding: 8px;
    display: flex;
    flex-direction: column;
    gap: 4px;
    border-bottom: 1px solid var(--border-color);
  }

  .input-row {
    display: flex;
    gap: 4px;
    align-items: center;
  }

  .replace-row {
    padding-left: 24px;
  }

  .toggle-replace {
    width: 20px;
    height: 20px;
    display: flex;
    align-items: center;
    justify-content: center;
    border: none;
    background: transparent;
    color: var(--text-muted);
    cursor: pointer;
    font-size: 10px;
    flex-shrink: 0;
  }

  .toggle-replace:hover {
    color: var(--text-primary);
  }

  .search-input {
    flex: 1;
    padding: 4px 8px;
    border: 1px solid var(--border-color);
    border-radius: 4px;
    background: var(--bg-primary);
    color: var(--text-primary);
    font-size: 12px;
    font-family: var(--font-sans);
    outline: none;
  }

  .search-input:focus {
    border-color: var(--accent);
  }

  .search-input::placeholder {
    color: var(--text-muted);
  }

  .option-btn {
    padding: 2px 6px;
    border: 1px solid var(--border-color);
    border-radius: 3px;
    background: transparent;
    color: var(--text-muted);
    font-size: 11px;
    font-family: var(--font-mono);
    cursor: pointer;
    flex-shrink: 0;
  }

  .option-btn:hover {
    background: var(--bg-hover);
  }

  .option-btn.active {
    background: var(--accent);
    color: var(--bg-primary);
    border-color: var(--accent);
  }

  .replace-all-btn {
    font-family: var(--font-sans);
  }

  .replace-all-btn:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }

  .search-results {
    flex: 1;
    overflow-y: auto;
  }

  .search-results::-webkit-scrollbar {
    width: 6px;
  }

  .search-results::-webkit-scrollbar-thumb {
    background: var(--bg-hover);
    border-radius: 3px;
  }

  .search-status {
    padding: 6px 12px;
    font-size: 11px;
    color: var(--text-muted);
  }

  .result-group {
    border-bottom: 1px solid var(--border-color);
  }

  .result-file {
    padding: 4px 12px;
    font-size: 12px;
    font-weight: 600;
    color: var(--text-primary);
    background: var(--bg-secondary);
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .result-count {
    font-size: 10px;
    font-weight: 400;
    padding: 1px 5px;
    border-radius: 8px;
    background: var(--bg-hover);
    color: var(--text-muted);
  }

  .result-line {
    display: flex;
    gap: 8px;
    padding: 4px 12px 4px 20px;
    font-size: 12px;
    cursor: pointer;
    border-left: 2px solid transparent;
  }

  .result-line:hover {
    background: var(--bg-hover);
  }

  .result-line.selected {
    background: var(--bg-hover);
    border-left-color: var(--accent);
  }

  .line-content-wrapper {
    display: flex;
    flex-direction: column;
    gap: 1px;
    overflow: hidden;
    min-width: 0;
  }

  .context-line {
    font-family: var(--font-mono);
    font-size: 10px;
    color: var(--text-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    opacity: 0.7;
  }

  .line-num {
    font-family: var(--font-mono);
    font-size: 11px;
    color: var(--text-muted);
    flex-shrink: 0;
    min-width: 28px;
    text-align: right;
  }

  .line-text {
    font-family: var(--font-mono);
    font-size: 11px;
    color: var(--text-secondary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .line-text :global(mark) {
    background: rgba(255, 200, 50, 0.3);
    color: var(--text-primary);
    border-radius: 2px;
    padding: 0 1px;
  }
</style>
