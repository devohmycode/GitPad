<script lang="ts">
  import { onMount } from 'svelte';
  import { EditorView, basicSetup } from 'codemirror';
  import { markdown } from '@codemirror/lang-markdown';
  import { languages } from '@codemirror/language-data';
  import { EditorState } from '@codemirror/state';
  import { gitpadTheme, gitpadHighlighting } from '$lib/editor/theme';
  import { markdownKeymap } from '$lib/editor/keybindings';
  import { cursorTracker } from '$lib/editor/cursor-tracker';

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
- Heading folding (click the arrows in the gutter)

### Keyboard Shortcuts

| Shortcut | Action |
|----------|--------|
| Ctrl+B | **Bold** |
| Ctrl+I | *Italic* |
| Ctrl+E | \`Code\` |
| Ctrl+Shift+S | ~~Strikethrough~~ |
| Ctrl+Z | Undo |
| Ctrl+Shift+Z | Redo |
| Ctrl+F | Find |
| Ctrl+H | Find & Replace |

\`\`\`javascript
// Code blocks with syntax highlighting
function greet(name) {
  return \`Hello, \${name}!\`;
}
\`\`\`

\`\`\`python
# Python works too
def fibonacci(n):
    a, b = 0, 1
    for _ in range(n):
        a, b = b, a + b
    return a
\`\`\`

> "The best way to predict the future is to invent it."
> — Alan Kay

---

Start writing your notes...
`;

  onMount(() => {
    view = new EditorView({
      doc: welcomeDoc,
      extensions: [
        basicSetup,
        markdown({ codeLanguages: languages }),
        gitpadTheme,
        gitpadHighlighting,
        markdownKeymap,
        cursorTracker,
        EditorView.lineWrapping,
        EditorState.tabSize.of(2),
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
