import { editorState } from './editor.svelte';

interface SessionTab {
  path: string;
  name: string;
  scrollTop: number;
}

interface SessionData {
  vaultPath: string | null;
  tabs: SessionTab[];
  activeTabIndex: number;
  viewMode: 'edit' | 'split' | 'preview';
  sidebarCollapsed: boolean;
  livePreview: boolean;
}

const SESSION_KEY = 'gitpad-session';

let saveTimer: ReturnType<typeof setTimeout> | null = null;

export function saveSession(vaultPath: string | null) {
  if (saveTimer) clearTimeout(saveTimer);
  saveTimer = setTimeout(() => {
    const data: SessionData = {
      vaultPath,
      tabs: editorState.tabs.map((t) => ({
        path: t.path,
        name: t.name,
        scrollTop: t.scrollTop,
      })),
      activeTabIndex: editorState.activeTabIndex,
      viewMode: editorState.viewMode,
      sidebarCollapsed: editorState.sidebarCollapsed,
      livePreview: editorState.livePreview,
    };
    localStorage.setItem(SESSION_KEY, JSON.stringify(data));
  }, 500);
}

export async function restoreSession(): Promise<SessionData | null> {
  const raw = localStorage.getItem(SESSION_KEY);
  if (!raw) return null;

  try {
    const data: SessionData = JSON.parse(raw);

    // Verify files still exist
    const { invoke } = await import('@tauri-apps/api/core');
    const validTabs: SessionTab[] = [];

    for (const tab of data.tabs) {
      try {
        await invoke('read_file', { filePath: tab.path });
        validTabs.push(tab);
      } catch {
        // File no longer exists, skip
      }
    }

    data.tabs = validTabs;
    if (data.activeTabIndex >= validTabs.length) {
      data.activeTabIndex = validTabs.length - 1;
    }

    return data;
  } catch {
    return null;
  }
}
