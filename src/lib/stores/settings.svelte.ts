const SETTINGS_KEY = 'gitpad-settings';

export type SyncInterval = 'off' | '1min' | '5min' | '15min' | '30min';

interface Settings {
  syncInterval: SyncInterval;
}

const defaultSettings: Settings = {
  syncInterval: 'off',
};

export const settingsState = $state<Settings>({ ...defaultSettings });

export const syncState = $state({
  status: 'idle' as 'idle' | 'syncing' | 'success' | 'error',
  lastSyncTime: null as Date | null,
});

export function loadSettings() {
  const raw = localStorage.getItem(SETTINGS_KEY);
  if (raw) {
    try {
      const data = JSON.parse(raw);
      Object.assign(settingsState, { ...defaultSettings, ...data });
    } catch {
      // Invalid data, use defaults
    }
  }
}

export function saveSettings() {
  localStorage.setItem(SETTINGS_KEY, JSON.stringify({ ...settingsState }));
}

export function setSyncInterval(interval: SyncInterval) {
  settingsState.syncInterval = interval;
  saveSettings();
}

export function getSyncMs(): number {
  const map: Record<SyncInterval, number> = {
    off: 0,
    '1min': 60_000,
    '5min': 300_000,
    '15min': 900_000,
    '30min': 1_800_000,
  };
  return map[settingsState.syncInterval];
}

export const syncIntervalLabels: Record<SyncInterval, string> = {
  off: 'Off',
  '1min': '1 min',
  '5min': '5 min',
  '15min': '15 min',
  '30min': '30 min',
};
