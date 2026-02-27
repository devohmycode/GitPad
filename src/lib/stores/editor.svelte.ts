export const editorState = $state({
  line: 1,
  col: 1,
  lines: 0,
  chars: 0,
  currentFile: null as string | null,
  currentFileName: null as string | null,
  dirty: false,
});
