<script lang="ts">
  import { onMount } from 'svelte';
  import { EditorView, basicSetup } from 'codemirror';
  import { markdown } from '@codemirror/lang-markdown';
  import { languages } from '@codemirror/language-data';
  import { EditorState } from '@codemirror/state';
  import { themeCompartment, getThemeExtension } from '$lib/editor/theme';
  import { livePreviewCompartment, livePreviewExtension } from '$lib/editor/live-preview';
  import { markdownKeymap } from '$lib/editor/keybindings';
  import { cursorTracker } from '$lib/editor/cursor-tracker';
  import { wikilinksExtension } from '$lib/editor/wikilinks';
  import { wikilinkCompletion } from '$lib/editor/wikilink-completion';
  import {
    editorState,
    openTab,
    markDirty,
    markClean,
    updateTabContent,
    setViewMode,
    closeDiff,
    pushNav,
    popNav,
    canGoBack,
  } from '$lib/stores/editor.svelte';
  import { themeState } from '$lib/stores/theme.svelte';
  import { refreshGitStatus } from '$lib/stores/git.svelte';
  import { metadataState, refreshMdFileNames, refreshVaultTags } from '$lib/stores/metadata.svelte';
  import { vaultState } from '$lib/stores/vault.svelte';
  import TabBar from './TabBar.svelte';
  import MarkdownPreview from './MarkdownPreview.svelte';
  import DiffView from './DiffView.svelte';

  let container: HTMLDivElement;
  let view: EditorView;
  let saveTimeout: ReturnType<typeof setTimeout> | null = null;
  let previewContent = $state('');

  const welcomeDoc = ``;

  async function handleWikilinkNavigate(target: string) {
    if (!vaultState.path) return;
    try {
      const { invoke } = await import('@tauri-apps/api/core');
      const resolved: string | null = await invoke('resolve_wikilink', {
        vaultPath: vaultState.path,
        linkName: target,
      });
      if (resolved) {
        // Push current location before navigating
        if (editorState.currentFile && editorState.currentFileName) {
          pushNav(editorState.currentFile, editorState.currentFileName, editorState.line);
        }
        const name = resolved.split(/[/\\]/).pop() || resolved;
        const content: string = await invoke('read_file', { filePath: resolved });
        loadContent(content, resolved, name);
      }
    } catch (e) {
      console.error('Wikilink navigation failed:', e);
    }
  }

  export async function goBack() {
    const entry = popNav();
    if (!entry) return;
    try {
      const { invoke } = await import('@tauri-apps/api/core');
      const content: string = await invoke('read_file', { filePath: entry.path });
      loadContent(content, entry.path, entry.name, entry.line);
    } catch (e) {
      console.error('Back navigation failed:', e);
    }
  }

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
    // Refresh md file names and tags for autocompletion
    refreshMdFileNames();
    refreshVaultTags();

    view = new EditorView({
      doc: welcomeDoc,
      extensions: [
        basicSetup,
        markdown({ codeLanguages: languages }),
        themeCompartment.of(getThemeExtension(themeState.theme)),
        livePreviewCompartment.of(editorState.livePreview ? livePreviewExtension() : []),
        markdownKeymap,
        cursorTracker,
        autoSave,
        EditorView.lineWrapping,
        EditorState.tabSize.of(2),
        wikilinksExtension(handleWikilinkNavigate),
        wikilinkCompletion(() => metadataState.mdFileNames, () => metadataState.tags),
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

  // React to live preview toggle
  $effect(() => {
    const lp = editorState.livePreview;
    if (view) {
      view.dispatch({
        effects: livePreviewCompartment.reconfigure(lp ? livePreviewExtension() : []),
      });
    }
  });

  export function loadContent(content: string, filePath: string, fileName: string, lineNumber?: number) {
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
    // Scroll to line if specified
    if (lineNumber && lineNumber > 0) {
      requestAnimationFrame(() => {
        gotoLine(lineNumber);
      });
    }
  }

  export function gotoLine(line: number) {
    if (!view) return;
    const doc = view.state.doc;
    const lineNum = Math.min(line, doc.lines);
    const lineInfo = doc.line(lineNum);
    view.dispatch({
      selection: { anchor: lineInfo.from },
      effects: EditorView.scrollIntoView(lineInfo.from, { y: 'center' }),
    });
    view.focus();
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

  async function handleConflictResolve(resolvedContent: string) {
    if (!editorState.diffConflictFilePath) return;
    try {
      const { invoke } = await import('@tauri-apps/api/core');
      await invoke('git_resolve_conflict', {
        vaultPath: vaultState.path,
        filePath: editorState.diffConflictFilePath,
        resolvedContent,
        autoStage: true,
      });
      closeDiff();
      refreshGitStatus();
    } catch (e) {
      console.error('Failed to resolve conflict:', e);
    }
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
        class="view-btn back-btn"
        onclick={goBack}
        disabled={!canGoBack()}
        title="Go Back (Alt+Left)"
      >
        <svg width="14" height="14" viewBox="0 0 16 16" fill="none">
          <path d="M10 3L5 8l5 5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>
        </svg>
      </button>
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
  {#if editorState.diffOpen}
    <DiffView
      oldContent={editorState.diffOld}
      newContent={editorState.diffNew}
      fileName={editorState.diffFileName}
      onClose={closeDiff}
      conflictMode={editorState.diffConflictMode}
      conflictHunks={editorState.diffConflictHunks}
      onResolve={handleConflictResolve}
    />
  {/if}
  <div class="editor-split" class:split-mode={editorState.viewMode === 'split'} class:editor-hidden={editorState.diffOpen}>
    <div
      class="editor-pane"
      class:editor-hidden={editorState.viewMode === 'preview'}
      bind:this={container}
    ></div>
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

  .back-btn:disabled {
    opacity: 0.3;
    cursor: default;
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

  .editor-hidden {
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
