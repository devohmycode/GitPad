import { EditorView } from '@codemirror/view';
import { editorState } from '../stores/editor.svelte';

let initialized = false;

export const cursorTracker = EditorView.updateListener.of((update) => {
  if (!initialized || update.selectionSet || update.docChanged) {
    initialized = true;
    const { state } = update;
    const pos = state.selection.main.head;
    const line = state.doc.lineAt(pos);
    editorState.line = line.number;
    editorState.col = pos - line.from + 1;
    editorState.lines = state.doc.lines;
    editorState.chars = state.doc.length;
  }
});
