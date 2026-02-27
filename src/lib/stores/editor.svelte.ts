export interface Tab {
  path: string;
  name: string;
  dirty: boolean;
  content: string;
  scrollTop: number;
}

export interface NavEntry {
  path: string;
  name: string;
  line: number;
}

export interface ConflictHunk {
  ours: string;
  theirs: string;
  ours_label: string;
  theirs_label: string;
}

export const editorState = $state({
  line: 1,
  col: 1,
  lines: 0,
  chars: 0,
  currentFile: null as string | null,
  currentFileName: null as string | null,
  dirty: false,
  tabs: [] as Tab[],
  activeTabIndex: -1,
  viewMode: 'edit' as 'edit' | 'split' | 'preview',
  livePreview: true,
  sidebarCollapsed: false,
  diffOpen: false,
  diffOld: '',
  diffNew: '',
  diffFileName: '',
  diffConflictMode: false,
  diffConflictHunks: [] as ConflictHunk[],
  diffConflictFilePath: '',
  navHistory: [] as NavEntry[],
});

export function findTab(path: string): number {
  return editorState.tabs.findIndex((t) => t.path === path);
}

export function openTab(path: string, name: string, content: string) {
  const existing = findTab(path);
  if (existing >= 0) {
    editorState.activeTabIndex = existing;
  } else {
    editorState.tabs.push({ path, name, dirty: false, content, scrollTop: 0 });
    editorState.activeTabIndex = editorState.tabs.length - 1;
  }
  editorState.currentFile = path;
  editorState.currentFileName = name;
  editorState.dirty = false;
}

export function closeTab(index: number) {
  editorState.tabs.splice(index, 1);
  if (editorState.tabs.length === 0) {
    editorState.activeTabIndex = -1;
    editorState.currentFile = null;
    editorState.currentFileName = null;
    editorState.dirty = false;
  } else if (editorState.activeTabIndex >= editorState.tabs.length) {
    editorState.activeTabIndex = editorState.tabs.length - 1;
    const tab = editorState.tabs[editorState.activeTabIndex];
    editorState.currentFile = tab.path;
    editorState.currentFileName = tab.name;
    editorState.dirty = tab.dirty;
  } else {
    const tab = editorState.tabs[editorState.activeTabIndex];
    editorState.currentFile = tab.path;
    editorState.currentFileName = tab.name;
    editorState.dirty = tab.dirty;
  }
}

export function switchTab(index: number) {
  if (index < 0 || index >= editorState.tabs.length) return;
  editorState.activeTabIndex = index;
  const tab = editorState.tabs[index];
  editorState.currentFile = tab.path;
  editorState.currentFileName = tab.name;
  editorState.dirty = tab.dirty;
}

export function markDirty() {
  editorState.dirty = true;
  if (editorState.activeTabIndex >= 0) {
    editorState.tabs[editorState.activeTabIndex].dirty = true;
  }
}

export function markClean() {
  editorState.dirty = false;
  if (editorState.activeTabIndex >= 0) {
    editorState.tabs[editorState.activeTabIndex].dirty = false;
  }
}

export function updateTabContent(content: string) {
  if (editorState.activeTabIndex >= 0) {
    editorState.tabs[editorState.activeTabIndex].content = content;
  }
}

export function togglePreview() {
  // Legacy toggle: edit <-> split
  editorState.viewMode = editorState.viewMode === 'edit' ? 'split' : 'edit';
}

export function cycleViewMode() {
  const modes: Array<'edit' | 'split' | 'preview'> = ['edit', 'split', 'preview'];
  const i = modes.indexOf(editorState.viewMode);
  editorState.viewMode = modes[(i + 1) % modes.length];
}

export function setViewMode(mode: 'edit' | 'split' | 'preview') {
  editorState.viewMode = mode;
}

export function openDiff(oldContent: string, newContent: string, fileName: string) {
  editorState.diffOld = oldContent;
  editorState.diffNew = newContent;
  editorState.diffFileName = fileName;
  editorState.diffOpen = true;
}

export function closeDiff() {
  editorState.diffOpen = false;
  editorState.diffConflictMode = false;
  editorState.diffConflictHunks = [];
  editorState.diffConflictFilePath = '';
}

export function openConflictDiff(hunks: ConflictHunk[], fileName: string, filePath: string) {
  editorState.diffConflictMode = true;
  editorState.diffConflictHunks = hunks;
  editorState.diffConflictFilePath = filePath;
  editorState.diffFileName = fileName;
  editorState.diffOpen = true;
}

export function toggleLivePreview() {
  editorState.livePreview = !editorState.livePreview;
}

export function pushNav(path: string, name: string, line: number) {
  editorState.navHistory.push({ path, name, line });
  // Cap history at 50 entries
  if (editorState.navHistory.length > 50) {
    editorState.navHistory.splice(0, editorState.navHistory.length - 50);
  }
}

export function popNav(): NavEntry | undefined {
  return editorState.navHistory.pop();
}

export function canGoBack(): boolean {
  return editorState.navHistory.length > 0;
}
