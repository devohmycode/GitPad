import { invoke } from '@tauri-apps/api/core';
import { vaultState } from './vault.svelte';

export interface Frontmatter {
  title?: string;
  tags: string[];
  aliases: string[];
  date?: string;
  extra: Record<string, unknown>;
}

export interface FileMetadata {
  file_path: string;
  file_name: string;
  frontmatter: Frontmatter | null;
  tags: string[];
}

export interface TagInfo {
  name: string;
  count: number;
  files: string[];
}

export const metadataState = $state({
  fileMeta: null as FileMetadata | null,
  tags: [] as TagInfo[],
  loading: false,
  mdFileNames: [] as string[],
});

export async function refreshFileMetadata(filePath: string) {
  try {
    metadataState.fileMeta = await invoke('parse_file_metadata', { filePath });
  } catch (e) {
    console.error('Failed to parse file metadata:', e);
    metadataState.fileMeta = null;
  }
}

export async function refreshVaultTags() {
  if (!vaultState.path) return;
  metadataState.loading = true;
  try {
    metadataState.tags = await invoke('get_vault_tags', {
      vaultPath: vaultState.path,
    });
  } catch (e) {
    console.error('Failed to get vault tags:', e);
    metadataState.tags = [];
  } finally {
    metadataState.loading = false;
  }
}

export async function refreshMdFileNames() {
  if (!vaultState.path) return;
  try {
    metadataState.mdFileNames = await invoke('list_vault_md_files', {
      vaultPath: vaultState.path,
    });
  } catch (e) {
    console.error('Failed to list md files:', e);
    metadataState.mdFileNames = [];
  }
}
