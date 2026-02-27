<script lang="ts">
  import type { ConflictHunk } from '$lib/stores/editor.svelte';

  let {
    oldContent = '',
    newContent = '',
    fileName,
    onClose,
    conflictMode = false,
    conflictHunks = [] as ConflictHunk[],
    onResolve,
  }: {
    oldContent?: string;
    newContent?: string;
    fileName: string;
    onClose: () => void;
    conflictMode?: boolean;
    conflictHunks?: ConflictHunk[];
    onResolve?: (resolvedContent: string) => void;
  } = $props();

  // ─── Normal diff types ───
  interface DiffLine {
    type: 'same' | 'added' | 'removed';
    oldNum: number | null;
    newNum: number | null;
    text: string;
  }

  interface SideBySidePair {
    left: { num: number | null; text: string; type: 'same' | 'removed' | 'empty' };
    right: { num: number | null; text: string; type: 'same' | 'added' | 'empty' };
  }

  // ─── Conflict resolution state ───
  let resolutions = $state<Record<number, 'ours' | 'theirs' | 'both'>>({});

  const allResolved = $derived(
    conflictMode && conflictHunks.length > 0 &&
    conflictHunks.every((_, i) => resolutions[i] != null)
  );

  function resolveHunk(index: number, choice: 'ours' | 'theirs' | 'both') {
    resolutions = { ...resolutions, [index]: choice };
  }

  function getResolvedContent(): string {
    // Rebuild the file: read original, replace conflict markers with chosen resolution
    const parts: string[] = [];
    for (let i = 0; i < conflictHunks.length; i++) {
      const hunk = conflictHunks[i];
      const choice = resolutions[i] ?? 'ours';
      if (choice === 'ours') {
        parts.push(hunk.ours);
      } else if (choice === 'theirs') {
        parts.push(hunk.theirs);
      } else {
        // both: ours then theirs
        parts.push(hunk.ours);
        if (hunk.ours && hunk.theirs) parts.push('\n');
        parts.push(hunk.theirs);
      }
    }
    return parts.join('\n');
  }

  function handleApplyResolution() {
    onResolve?.(getResolvedContent());
  }

  // ─── Normal diff computation ───
  const sideBySideLines = $derived.by(() => {
    if (conflictMode) return [];
    const oldLines = oldContent.split('\n');
    const newLines = newContent.split('\n');
    const diff = computeDiff(oldLines, newLines);
    return toSideBySide(diff);
  });

  function computeDiff(oldLines: string[], newLines: string[]): DiffLine[] {
    const m = oldLines.length;
    const n = newLines.length;
    const dp: number[][] = Array.from({ length: m + 1 }, () => Array(n + 1).fill(0));
    for (let i = 1; i <= m; i++) {
      for (let j = 1; j <= n; j++) {
        if (oldLines[i - 1] === newLines[j - 1]) {
          dp[i][j] = dp[i - 1][j - 1] + 1;
        } else {
          dp[i][j] = Math.max(dp[i - 1][j], dp[i][j - 1]);
        }
      }
    }

    let i = m, j = n;
    const temp: DiffLine[] = [];
    while (i > 0 || j > 0) {
      if (i > 0 && j > 0 && oldLines[i - 1] === newLines[j - 1]) {
        temp.push({ type: 'same', oldNum: i, newNum: j, text: oldLines[i - 1] });
        i--; j--;
      } else if (j > 0 && (i === 0 || dp[i][j - 1] >= dp[i - 1][j])) {
        temp.push({ type: 'added', oldNum: null, newNum: j, text: newLines[j - 1] });
        j--;
      } else {
        temp.push({ type: 'removed', oldNum: i, newNum: null, text: oldLines[i - 1] });
        i--;
      }
    }
    return temp.reverse();
  }

  function toSideBySide(diffLines: DiffLine[]): SideBySidePair[] {
    const pairs: SideBySidePair[] = [];
    let idx = 0;

    while (idx < diffLines.length) {
      const line = diffLines[idx];
      if (line.type === 'same') {
        pairs.push({
          left: { num: line.oldNum, text: line.text, type: 'same' },
          right: { num: line.newNum, text: line.text, type: 'same' },
        });
        idx++;
      } else {
        const removed: DiffLine[] = [];
        const added: DiffLine[] = [];
        while (idx < diffLines.length && diffLines[idx].type !== 'same') {
          if (diffLines[idx].type === 'removed') removed.push(diffLines[idx]);
          else added.push(diffLines[idx]);
          idx++;
        }
        const maxLen = Math.max(removed.length, added.length);
        for (let k = 0; k < maxLen; k++) {
          pairs.push({
            left: k < removed.length
              ? { num: removed[k].oldNum, text: removed[k].text, type: 'removed' }
              : { num: null, text: '', type: 'empty' },
            right: k < added.length
              ? { num: added[k].newNum, text: added[k].text, type: 'added' }
              : { num: null, text: '', type: 'empty' },
          });
        }
      }
    }
    return pairs;
  }

  function escapeHtml(s: string): string {
    return s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
  }

  // Synchronized scrolling
  let leftPane: HTMLDivElement;
  let rightPane: HTMLDivElement;
  let syncing = false;

  function syncScroll(source: HTMLDivElement, target: HTMLDivElement) {
    if (syncing) return;
    syncing = true;
    target.scrollTop = source.scrollTop;
    requestAnimationFrame(() => { syncing = false; });
  }
</script>

<div class="diff-view">
  <div class="diff-header">
    <span class="diff-title">{fileName}</span>
    {#if conflictMode}
      <span class="diff-label conflict-label">CONFLICT</span>
    {:else}
      <div class="diff-labels">
        <span class="diff-label old-label">HEAD</span>
        <span class="diff-label new-label">Working</span>
      </div>
    {/if}
    {#if conflictMode && allResolved}
      <button class="resolve-apply-btn" onclick={handleApplyResolution}>
        Apply Resolution
      </button>
    {/if}
    <button class="diff-close" onclick={onClose} title="Close diff">
      <svg width="14" height="14" viewBox="0 0 16 16" fill="none">
        <path d="M4 4l8 8M12 4l-8 8" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>
      </svg>
    </button>
  </div>

  {#if conflictMode}
    <!-- Conflict resolution mode -->
    <div class="conflict-body">
      {#each conflictHunks as hunk, i (i)}
        <div class="conflict-hunk" class:resolved={resolutions[i] != null}>
          <div class="conflict-hunk-header">
            <span class="hunk-label">Conflict #{i + 1}</span>
            <div class="hunk-actions">
              <button
                class="hunk-btn ours"
                class:selected={resolutions[i] === 'ours'}
                onclick={() => resolveHunk(i, 'ours')}
              >Keep Mine</button>
              <button
                class="hunk-btn theirs"
                class:selected={resolutions[i] === 'theirs'}
                onclick={() => resolveHunk(i, 'theirs')}
              >Keep Theirs</button>
              <button
                class="hunk-btn both"
                class:selected={resolutions[i] === 'both'}
                onclick={() => resolveHunk(i, 'both')}
              >Keep Both</button>
            </div>
          </div>
          <div class="conflict-sides">
            <div class="conflict-side ours-side">
              <div class="side-label">{hunk.ours_label || 'Ours (HEAD)'}</div>
              <pre class="side-content">{hunk.ours || '(empty)'}</pre>
            </div>
            <div class="conflict-side theirs-side">
              <div class="side-label">{hunk.theirs_label || 'Theirs'}</div>
              <pre class="side-content">{hunk.theirs || '(empty)'}</pre>
            </div>
          </div>
        </div>
      {/each}
    </div>
  {:else}
    <!-- Side-by-side diff mode -->
    <div class="diff-columns">
      <div class="diff-col-header">
        <span class="col-label old-label">HEAD</span>
      </div>
      <div class="diff-col-header">
        <span class="col-label new-label">Working</span>
      </div>
    </div>
    <div class="diff-body-sbs">
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div
        class="diff-pane"
        bind:this={leftPane}
        onscroll={() => rightPane && syncScroll(leftPane, rightPane)}
      >
        <table class="diff-table">
          <tbody>
            {#each sideBySideLines as pair, i (i)}
              <tr class="diff-line {pair.left.type}">
                <td class="line-num">{pair.left.num ?? ''}</td>
                <td class="line-prefix">
                  {#if pair.left.type === 'removed'}-{:else if pair.left.type === 'empty'}&nbsp;{:else}&nbsp;{/if}
                </td>
                <td class="line-content">{@html escapeHtml(pair.left.text) || '&nbsp;'}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div
        class="diff-pane"
        bind:this={rightPane}
        onscroll={() => leftPane && syncScroll(rightPane, leftPane)}
      >
        <table class="diff-table">
          <tbody>
            {#each sideBySideLines as pair, i (i)}
              <tr class="diff-line {pair.right.type}">
                <td class="line-num">{pair.right.num ?? ''}</td>
                <td class="line-prefix">
                  {#if pair.right.type === 'added'}+{:else if pair.right.type === 'empty'}&nbsp;{:else}&nbsp;{/if}
                </td>
                <td class="line-content">{@html escapeHtml(pair.right.text) || '&nbsp;'}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    </div>
  {/if}
</div>

<style>
  .diff-view {
    display: flex;
    flex-direction: column;
    height: 100%;
    overflow: hidden;
    background: var(--bg-primary);
  }

  .diff-header {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 8px 16px;
    background: var(--bg-secondary);
    border-bottom: 1px solid var(--border-color);
    flex-shrink: 0;
  }

  .diff-title {
    font-size: 13px;
    font-weight: 600;
    color: var(--text-primary);
  }

  .diff-labels {
    display: flex;
    gap: 6px;
    flex: 1;
  }

  .diff-label {
    font-size: 10px;
    padding: 1px 8px;
    border-radius: 3px;
    font-weight: 600;
  }

  .old-label {
    background: hsla(0, 70%, 50%, 0.15);
    color: var(--git-deleted);
  }

  .new-label {
    background: hsla(120, 70%, 40%, 0.15);
    color: var(--git-added);
  }

  .conflict-label {
    background: hsla(40, 90%, 50%, 0.15);
    color: var(--git-modified);
    flex: 1;
  }

  .resolve-apply-btn {
    padding: 4px 12px;
    border: none;
    border-radius: 4px;
    background: var(--accent);
    color: var(--bg-primary);
    font-size: 11px;
    font-weight: 600;
    cursor: pointer;
    font-family: var(--font-sans);
  }

  .resolve-apply-btn:hover {
    opacity: 0.9;
  }

  .diff-close {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 24px;
    height: 24px;
    border: none;
    background: transparent;
    color: var(--text-muted);
    cursor: pointer;
    border-radius: 4px;
    flex-shrink: 0;
  }

  .diff-close:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  /* ─── Side-by-side diff ─── */
  .diff-columns {
    display: grid;
    grid-template-columns: 1fr 1fr;
    border-bottom: 1px solid var(--border-color);
    flex-shrink: 0;
  }

  .diff-col-header {
    padding: 4px 12px;
    background: var(--bg-secondary);
  }

  .col-label {
    font-size: 10px;
    padding: 1px 8px;
    border-radius: 3px;
    font-weight: 600;
  }

  .diff-body-sbs {
    flex: 1;
    display: grid;
    grid-template-columns: 1fr 1fr;
    overflow: hidden;
  }

  .diff-pane {
    overflow: auto;
    border-right: 1px solid var(--border-color);
  }

  .diff-pane:last-child {
    border-right: none;
  }

  .diff-pane::-webkit-scrollbar {
    width: 8px;
    height: 8px;
  }

  .diff-pane::-webkit-scrollbar-thumb {
    background: var(--bg-hover);
    border-radius: 4px;
  }

  .diff-table {
    width: 100%;
    border-collapse: collapse;
    font-family: var(--font-mono);
    font-size: 12px;
    line-height: 1.5;
  }

  .diff-line.added {
    background: hsla(120, 70%, 40%, 0.08);
  }

  .diff-line.removed {
    background: hsla(0, 70%, 50%, 0.08);
  }

  .diff-line.empty {
    background: var(--bg-secondary);
  }

  .line-num {
    width: 40px;
    min-width: 40px;
    padding: 0 8px;
    text-align: right;
    color: var(--text-muted);
    font-size: 11px;
    user-select: none;
    border-right: 1px solid var(--border-color);
    vertical-align: top;
  }

  .line-prefix {
    width: 16px;
    min-width: 16px;
    padding: 0 2px;
    text-align: center;
    user-select: none;
    vertical-align: top;
  }

  .diff-line.added .line-prefix {
    color: var(--git-added);
    font-weight: 700;
  }

  .diff-line.removed .line-prefix {
    color: var(--git-deleted);
    font-weight: 700;
  }

  .line-content {
    padding: 0 12px;
    white-space: pre;
    color: var(--text-primary);
  }

  .diff-line.removed .line-content {
    color: var(--text-muted);
  }

  /* ─── Conflict resolution ─── */
  .conflict-body {
    flex: 1;
    overflow-y: auto;
    padding: 8px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .conflict-body::-webkit-scrollbar {
    width: 8px;
  }

  .conflict-body::-webkit-scrollbar-thumb {
    background: var(--bg-hover);
    border-radius: 4px;
  }

  .conflict-hunk {
    border: 1px solid var(--border-color);
    border-radius: 6px;
    overflow: hidden;
  }

  .conflict-hunk.resolved {
    border-color: var(--accent);
  }

  .conflict-hunk-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 6px 12px;
    background: var(--bg-secondary);
    border-bottom: 1px solid var(--border-color);
  }

  .hunk-label {
    font-size: 11px;
    font-weight: 600;
    color: var(--text-muted);
  }

  .hunk-actions {
    display: flex;
    gap: 4px;
  }

  .hunk-btn {
    padding: 3px 10px;
    border: 1px solid var(--border-color);
    border-radius: 4px;
    background: var(--bg-surface);
    color: var(--text-primary);
    font-size: 11px;
    cursor: pointer;
    font-family: var(--font-sans);
  }

  .hunk-btn:hover {
    background: var(--bg-hover);
  }

  .hunk-btn.selected {
    background: var(--accent);
    color: var(--bg-primary);
    border-color: var(--accent);
  }

  .conflict-sides {
    display: grid;
    grid-template-columns: 1fr 1fr;
  }

  .conflict-side {
    padding: 8px 12px;
    overflow: auto;
  }

  .ours-side {
    border-right: 1px solid var(--border-color);
    background: hsla(0, 70%, 50%, 0.04);
  }

  .theirs-side {
    background: hsla(120, 70%, 40%, 0.04);
  }

  .side-label {
    font-size: 10px;
    font-weight: 600;
    color: var(--text-muted);
    margin-bottom: 4px;
    text-transform: uppercase;
    letter-spacing: 0.3px;
  }

  .side-content {
    font-family: var(--font-mono);
    font-size: 12px;
    line-height: 1.5;
    color: var(--text-primary);
    margin: 0;
    white-space: pre-wrap;
    word-break: break-word;
  }
</style>
