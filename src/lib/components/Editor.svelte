<script lang="ts">
  import { onMount } from 'svelte';
  import { EditorView, basicSetup } from 'codemirror';
  import { markdown } from '@codemirror/lang-markdown';
  import { languages } from '@codemirror/language-data';
  import { EditorState } from '@codemirror/state';
  import { themeCompartment, getThemeExtension } from '$lib/editor/theme';
  import { markdownKeymap } from '$lib/editor/keybindings';
  import { cursorTracker } from '$lib/editor/cursor-tracker';
  import {
    editorState,
    openTab,
    markDirty,
    markClean,
    updateTabContent,
    setViewMode,
  } from '$lib/stores/editor.svelte';
  import { themeState } from '$lib/stores/theme.svelte';
  import { refreshGitStatus } from '$lib/stores/git.svelte';
  import TabBar from './TabBar.svelte';
  import MarkdownPreview from './MarkdownPreview.svelte';

  let container: HTMLDivElement;
  let view: EditorView;
  let saveTimeout: ReturnType<typeof setTimeout> | null = null;
  let previewContent = $state('');

  const welcomeDoc = `# Welcome to GitPad

Your knowledge, versioned. A Markdown editor that thinks in Git.

## Getting Started

1. Click the **folder icon** in the sidebar (or the "Open Vault" button)
2. Select a folder containing your Markdown files
3. Click any file in the tree to open it
4. Start editing — files save automatically

## Features

- **File Explorer** — Browse your vault with a tree view
- **Auto-save** — Changes saved 500ms after you stop typing
- **Syntax Highlighting** — Markdown, code blocks, and more
- **Keyboard Shortcuts** — Ctrl+B, Ctrl+I, Ctrl+E, Ctrl+Shift+S
- **Live Preview** — Toggle with Ctrl+Shift+V

> Open a vault to get started...
`;

  const autoSave = EditorView.updateListener.of((update) => {
    if (update.docChanged) {
      previewContent = update.state.doc.toString();
    }
    if (update.docChanged && editorState.currentFile) {
      markDirty();
      updateTabContent(update.state.doc.toString());
      if (saveTimeout) clearTimeout(saveTimeout);
      saveTimeout = setTimeout(async () => {
        try {
          const { invoke } = await import('@tauri-apps/api/core');
          await invoke('write_file', {
            filePath: editorState.currentFile,
            content: update.state.doc.toString(),
          });
          markClean();
          refreshGitStatus();
        } catch (e) {
          console.error('Auto-save failed:', e);
        }
      }, 500);
    }
  });

  onMount(() => {
    view = new EditorView({
      doc: welcomeDoc,
      extensions: [
        basicSetup,
        markdown({ codeLanguages: languages }),
        themeCompartment.of(getThemeExtension(themeState.theme)),
        markdownKeymap,
        cursorTracker,
        autoSave,
        EditorView.lineWrapping,
        EditorState.tabSize.of(2),
      ],
      parent: container,
    });
    previewContent = welcomeDoc;

    return () => {
      if (saveTimeout) clearTimeout(saveTimeout);
      view.destroy();
    };
  });

  // React to theme changes
  $effect(() => {
    const theme = themeState.theme;
    if (view) {
      view.dispatch({
        effects: themeCompartment.reconfigure(getThemeExtension(theme)),
      });
    }
  });

  export function loadContent(content: string, filePath: string, fileName: string) {
    if (!view) return;
    // Save current tab's scroll position
    if (editorState.activeTabIndex >= 0) {
      editorState.tabs[editorState.activeTabIndex].scrollTop = view.scrollDOM.scrollTop;
    }
    // Open tab and set content
    openTab(filePath, fileName, content);
    view.dispatch({
      changes: { from: 0, to: view.state.doc.length, insert: content },
    });
  }

  function handleTabSwitch(index: number) {
    if (!view) return;
    const tab = editorState.tabs[index];
    if (!tab) return;
    // Save current scroll
    if (editorState.activeTabIndex >= 0 && editorState.activeTabIndex !== index) {
      const prevTab = editorState.tabs[editorState.activeTabIndex];
      if (prevTab) prevTab.scrollTop = view.scrollDOM.scrollTop;
    }
    // Load tab content
    view.dispatch({
      changes: { from: 0, to: view.state.doc.length, insert: tab.content },
    });
    // Restore scroll
    requestAnimationFrame(() => {
      view.scrollDOM.scrollTop = tab.scrollTop;
    });
  }

  export function handleTabSwitchFromPage(index: number) {
    handleTabSwitch(index);
  }

  export function showWelcome() {
    if (!view) return;
    view.dispatch({
      changes: { from: 0, to: view.state.doc.length, insert: welcomeDoc },
    });
  }

  export function getContent(): string {
    return view?.state.doc.toString() ?? '';
  }
</script>

<div class="editor-area">
  <div class="editor-toolbar">
    <div class="toolbar-left">
      <TabBar onTabSwitch={handleTabSwitch} onAllClosed={showWelcome} />
    </div>
    <div class="view-toggle">
      <button
        class="view-btn"
        class:active={editorState.viewMode === 'edit'}
        onclick={() => setViewMode('edit')}
        title="Editor only"
      >
        <svg width="14" height="14" viewBox="0 0 16 16" fill="none">
          <rect x="1" y="2" width="14" height="12" rx="1.5" stroke="currentColor" stroke-width="1.2"/>
          <path d="M4 6h8M4 8.5h6M4 11h4" stroke="currentColor" stroke-width="1" stroke-linecap="round"/>
        </svg>
      </button>
      <button
        class="view-btn"
        class:active={editorState.viewMode === 'split'}
        onclick={() => setViewMode('split')}
        title="Split view"
      >
        <svg width="14" height="14" viewBox="0 0 16 16" fill="none">
          <rect x="1" y="2" width="14" height="12" rx="1.5" stroke="currentColor" stroke-width="1.2"/>
          <path d="M8 2v12" stroke="currentColor" stroke-width="1.2"/>
        </svg>
      </button>
      <button
        class="view-btn"
        class:active={editorState.viewMode === 'preview'}
        onclick={() => setViewMode('preview')}
        title="Preview only"
      >
        <svg width="14" height="14" viewBox="0 0 16 16" fill="none">
          <rect x="1" y="2" width="14" height="12" rx="1.5" stroke="currentColor" stroke-width="1.2"/>
          <path d="M5 8l2 2 4-4" stroke="currentColor" stroke-width="1.2" stroke-linecap="round" stroke-linejoin="round"/>
        </svg>
      </button>
    </div>
  </div>
  <div class="editor-split" class:split-mode={editorState.viewMode === 'split'}>
    {#if editorState.viewMode !== 'preview'}
      <div class="editor-pane" bind:this={container}></div>
    {:else}
      <div class="editor-pane editor-hidden" bind:this={container}></div>
    {/if}
    {#if editorState.viewMode === 'split' || editorState.viewMode === 'preview'}
      <MarkdownPreview content={previewContent} />
    {/if}
  </div>
</div>

<style>
  .editor-area {
    grid-area: editor;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .editor-toolbar {
    display: flex;
    align-items: center;
    background: var(--bg-secondary);
    border-bottom: 1px solid var(--border-color);
    flex-shrink: 0;
    min-height: 32px;
  }

  .toolbar-left {
    flex: 1;
    min-width: 0;
    overflow: hidden;
  }

  .view-toggle {
    display: flex;
    align-items: center;
    gap: 2px;
    padding: 0 8px;
    flex-shrink: 0;
  }

  .view-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 26px;
    height: 22px;
    border: none;
    border-radius: 4px;
    background: transparent;
    color: var(--text-muted);
    cursor: pointer;
  }

  .view-btn:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .view-btn.active {
    background: var(--bg-surface);
    color: var(--accent);
  }

  .editor-split {
    flex: 1;
    display: flex;
    overflow: hidden;
  }

  .editor-pane {
    flex: 1;
    overflow: hidden;
    user-select: text;
  }

  .editor-pane.editor-hidden {
    position: absolute;
    width: 0;
    height: 0;
    overflow: hidden;
    opacity: 0;
    pointer-events: none;
  }

  .editor-split.split-mode .editor-pane {
    flex: 1;
  }

  .editor-split.split-mode :global(.preview-pane) {
    flex: 1;
  }
</style>
