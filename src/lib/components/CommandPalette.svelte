<script lang="ts">
  import { vaultState, type FileEntry } from '$lib/stores/vault.svelte';
  import { editorState, togglePreview } from '$lib/stores/editor.svelte';
  import { gitState, gitPush, gitPull, listBranches, checkoutBranch } from '$lib/stores/git.svelte';

  let {
    open = $bindable(false),
    onFileSelect,
    onOpenVault,
    onToggleTheme,
    onShowGit,
    onShowSearch,
  }: {
    open: boolean;
    onFileSelect: (path: string, name: string) => void;
    onOpenVault: () => void;
    onToggleTheme: () => void;
    onShowGit: () => void;
    onShowSearch: () => void;
  } = $props();

  let query = $state('');
  let selectedIndex = $state(0);
  let inputEl: HTMLInputElement;
  let showBranches = $state(false);
  let branchItems = $state<PaletteItem[]>([]);

  interface PaletteItem {
    label: string;
    description: string;
    kind: 'file' | 'command';
    action: () => void;
  }

  function flattenFiles(entries: FileEntry[]): FileEntry[] {
    const result: FileEntry[] = [];
    for (const entry of entries) {
      if (!entry.is_dir) {
        result.push(entry);
      }
      if (entry.children) {
        result.push(...flattenFiles(entry.children));
      }
    }
    return result;
  }

  function fuzzyMatch(query: string, text: string): boolean {
    const q = query.toLowerCase();
    const t = text.toLowerCase();
    let qi = 0;
    for (let ti = 0; ti < t.length && qi < q.length; ti++) {
      if (t[ti] === q[qi]) qi++;
    }
    return qi === q.length;
  }

  const commands: PaletteItem[] = [
    {
      label: 'Open Vault',
      description: 'Select a folder to use as vault',
      kind: 'command',
      action: () => { close(); onOpenVault(); },
    },
    {
      label: 'Toggle Theme',
      description: 'Switch between light and dark mode',
      kind: 'command',
      action: () => { close(); onToggleTheme(); },
    },
    {
      label: 'Toggle Preview',
      description: 'Show/hide markdown preview (Ctrl+Shift+V)',
      kind: 'command',
      action: () => { close(); togglePreview(); },
    },
    {
      label: 'Search in Files',
      description: 'Find text across vault files (Ctrl+Shift+F)',
      kind: 'command',
      action: () => { close(); onShowSearch(); },
    },
    {
      label: 'Source Control',
      description: 'Show git changes and commit',
      kind: 'command',
      action: () => { close(); onShowGit(); },
    },
    {
      label: 'Git: Push',
      description: 'Push commits to remote',
      kind: 'command',
      action: async () => { close(); try { await gitPush(); } catch (e) { console.error(e); } },
    },
    {
      label: 'Git: Pull',
      description: 'Pull changes from remote',
      kind: 'command',
      action: async () => { close(); try { await gitPull(); } catch (e) { console.error(e); } },
    },
    {
      label: 'Git: Switch Branch',
      description: 'Checkout a different branch',
      kind: 'command',
      action: async () => {
        const branches = await listBranches();
        branchItems = branches.map((b) => ({
          label: b.name,
          description: b.is_current ? 'current' : '',
          kind: 'command' as const,
          action: async () => {
            close();
            try { await checkoutBranch(b.name); } catch (e) { console.error(e); }
          },
        }));
        query = '';
        selectedIndex = 0;
        showBranches = true;
      },
    },
  ];

  const items = $derived.by(() => {
    if (showBranches) {
      const q = query.trim();
      return branchItems.filter((b) => q === '' || fuzzyMatch(q, b.label));
    }

    const results: PaletteItem[] = [];
    const q = query.trim();

    if (q === '' || !q.startsWith('>')) {
      // File mode: show files first, then commands
      const files = flattenFiles(vaultState.files);
      for (const f of files) {
        if (q === '' || fuzzyMatch(q, f.name)) {
          const relativePath = vaultState.path
            ? f.path.replace(vaultState.path, '').replace(/^[/\\]/, '')
            : f.path;
          results.push({
            label: f.name,
            description: relativePath,
            kind: 'file',
            action: () => { close(); onFileSelect(f.path, f.name); },
          });
        }
      }
    }

    // Commands (always shown, filtered by query)
    const cmdQuery = q.startsWith('>') ? q.slice(1).trim() : q;
    for (const cmd of commands) {
      if (cmdQuery === '' || fuzzyMatch(cmdQuery, cmd.label)) {
        results.push(cmd);
      }
    }

    return results;
  });

  $effect(() => {
    if (open) {
      query = '';
      selectedIndex = 0;
      showBranches = false;
      branchItems = [];
      // Focus input next tick
      requestAnimationFrame(() => inputEl?.focus());
    }
  });

  // Clamp selected index when items change
  $effect(() => {
    if (selectedIndex >= items.length) {
      selectedIndex = Math.max(0, items.length - 1);
    }
  });

  function close() {
    open = false;
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      e.preventDefault();
      close();
    } else if (e.key === 'ArrowDown') {
      e.preventDefault();
      selectedIndex = Math.min(selectedIndex + 1, items.length - 1);
      scrollToSelected();
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      selectedIndex = Math.max(selectedIndex - 1, 0);
      scrollToSelected();
    } else if (e.key === 'Enter') {
      e.preventDefault();
      if (items[selectedIndex]) {
        items[selectedIndex].action();
      }
    }
  }

  function scrollToSelected() {
    requestAnimationFrame(() => {
      const el = document.querySelector('.palette-item.selected');
      el?.scrollIntoView({ block: 'nearest' });
    });
  }

  function handleBackdropClick(e: MouseEvent) {
    if ((e.target as HTMLElement).classList.contains('palette-backdrop')) {
      close();
    }
  }
</script>

{#if open}
  <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
  <div class="palette-backdrop" onclick={handleBackdropClick}>
    <div class="palette">
      <input
        bind:this={inputEl}
        bind:value={query}
        class="palette-input"
        placeholder={showBranches ? "Select a branch..." : "Search files or type > for commands..."}
        onkeydown={handleKeydown}
      />
      <div class="palette-list">
        {#if items.length === 0}
          <div class="palette-empty">No results</div>
        {:else}
          {#each items as item, i (item.label + item.description)}
            <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
            <div
              class="palette-item"
              class:selected={i === selectedIndex}
              onclick={() => item.action()}
              onmouseenter={() => selectedIndex = i}
            >
              <span class="item-icon">{item.kind === 'file' ? '📄' : '⚡'}</span>
              <div class="item-text">
                <span class="item-label">{item.label}</span>
                <span class="item-desc">{item.description}</span>
              </div>
              {#if item.kind === 'command'}
                <span class="item-badge">command</span>
              {/if}
            </div>
          {/each}
        {/if}
      </div>
    </div>
  </div>
{/if}

<style>
  .palette-backdrop {
    position: fixed;
    inset: 0;
    z-index: 1000;
    background: rgba(0, 0, 0, 0.5);
    display: flex;
    justify-content: center;
    padding-top: 20%;
  }

  .palette {
    width: 500px;
    max-height: 400px;
    background: var(--bg-secondary);
    border: 1px solid var(--border-color);
    border-radius: 8px;
    box-shadow: 0 8px 32px rgba(0, 0, 0, 0.5);
    display: flex;
    flex-direction: column;
    overflow: hidden;
    align-self: flex-start;
  }

  .palette-input {
    padding: 12px 16px;
    border: none;
    border-bottom: 1px solid var(--border-color);
    background: var(--bg-secondary);
    color: var(--text-primary);
    font-size: 14px;
    font-family: var(--font-sans);
    outline: none;
  }

  .palette-input::placeholder {
    color: var(--text-muted);
  }

  .palette-list {
    overflow-y: auto;
    max-height: 350px;
    padding: 4px 0;
  }

  .palette-list::-webkit-scrollbar {
    width: 6px;
  }

  .palette-list::-webkit-scrollbar-thumb {
    background: var(--bg-hover);
    border-radius: 3px;
  }

  .palette-item {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 16px;
    cursor: pointer;
  }

  .palette-item:hover,
  .palette-item.selected {
    background: var(--bg-surface);
  }

  .item-icon {
    font-size: 14px;
    flex-shrink: 0;
    width: 20px;
    text-align: center;
  }

  .item-text {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: baseline;
    gap: 8px;
  }

  .item-label {
    font-size: 13px;
    color: var(--text-primary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .item-desc {
    font-size: 11px;
    color: var(--text-muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .item-badge {
    font-size: 10px;
    padding: 1px 6px;
    border-radius: 3px;
    background: var(--bg-hover);
    color: var(--text-muted);
    flex-shrink: 0;
  }

  .palette-empty {
    padding: 16px;
    text-align: center;
    font-size: 13px;
    color: var(--text-muted);
  }
</style>
