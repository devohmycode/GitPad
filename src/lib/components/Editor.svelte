<script lang="ts">
  import { onMount } from 'svelte';
  import { EditorView, basicSetup } from 'codemirror';
  import { markdown } from '@codemirror/lang-markdown';
  import { languages } from '@codemirror/language-data';
  import { oneDark } from '@codemirror/theme-one-dark';

  let container: HTMLDivElement;
  let view: EditorView;

  const welcomeDoc = `# Welcome to GitPad

Your knowledge, versioned. A Markdown editor that thinks in Git.

## Getting Started

- Open a **vault** (local folder) to start editing
- Files are saved automatically as you type
- Sync with GitHub for version control

## Features

- Full Markdown support with syntax highlighting
- \`Code blocks\` with language detection
- **Bold**, *italic*, and ~~strikethrough~~

\`\`\`javascript
console.log("Hello from GitPad!");
\`\`\`

> Start writing your notes...
`;

  onMount(() => {
    view = new EditorView({
      doc: welcomeDoc,
      extensions: [
        basicSetup,
        markdown({ codeLanguages: languages }),
        oneDark,
        EditorView.theme({
          '&': { height: '100%' },
          '.cm-scroller': { overflow: 'auto', fontFamily: 'var(--font-mono)', fontSize: '14px' },
          '.cm-gutters': { background: 'var(--bg-primary)', border: 'none' },
        }),
      ],
      parent: container,
    });

    return () => view.destroy();
  });
</script>

<div class="editor-pane" bind:this={container}></div>

<style>
  .editor-pane {
    grid-area: editor;
    overflow: hidden;
    user-select: text;
  }
</style>
