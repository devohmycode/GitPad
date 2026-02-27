<script lang="ts">
  import { onMount } from 'svelte';
  import { EditorView, basicSetup } from 'codemirror';
  import { markdown } from '@codemirror/lang-markdown';
  import { languages } from '@codemirror/language-data';
  import { EditorState } from '@codemirror/state';
  import { themeCompartment, getThemeExtension } from '$lib/editor/theme';
  import { markdownKeymap } from '$lib/editor/keybindings';
  import { cursorTracker } from '$lib/editor/cursor-tracker';
  import { editorState } from '$lib/stores/editor.svelte';
  import { themeState } from '$lib/stores/theme.svelte';
  import { refreshGitStatus } from '$lib/stores/git.svelte';

  let container: HTMLDivElement;
  let view: EditorView;
  let saveTimeout: ReturnType<typeof setTimeout> | null = null;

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

> Open a vault to get started...
`;

  const autoSave = EditorView.updateListener.of((update) => {
    if (update.docChanged && editorState.currentFile) {
      editorState.dirty = true;
      if (saveTimeout) clearTimeout(saveTimeout);
      saveTimeout = setTimeout(async () => {
        try {
          const { invoke } = await import('@tauri-apps/api/core');
          await invoke('write_file', {
            filePath: editorState.currentFile,
            content: update.state.doc.toString(),
          });
          editorState.dirty = false;
          // Refresh git status after save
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
    view.dispatch({
      changes: { from: 0, to: view.state.doc.length, insert: content },
    });
    editorState.currentFile = filePath;
    editorState.currentFileName = fileName;
    editorState.dirty = false;
  }
</script>

<div class="editor-pane" bind:this={container}></div>

<style>
  .editor-pane {
    grid-area: editor;
    overflow: hidden;
    user-select: text;
  }
</style>
