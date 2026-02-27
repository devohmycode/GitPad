import { invoke } from '@tauri-apps/api/core';
import { vaultState } from './vault.svelte';

export type GitFileStatus =
  | 'Modified'
  | 'Added'
  | 'Deleted'
  | 'Renamed'
  | 'Untracked'
  | 'Ignored'
  | 'Conflicted'
  | 'Staged'
  | 'StagedModified'
  | 'StagedDeleted'
  | 'StagedRenamed';

export interface GitRepoInfo {
  is_repo: boolean;
  branch: string | null;
  ahead: number;
  behind: number;
  has_remote: boolean;
}

export interface GitStatusResult {
  info: GitRepoInfo;
  files: Record<string, GitFileStatus>;
}

export interface GitLogEntry {
  id: string;
  summary: string;
  author: string;
  time: number;
}

export const gitState = $state({
  info: {
    is_repo: false,
    branch: null as string | null,
    ahead: 0,
    behind: 0,
    has_remote: false,
  },
  files: {} as Record<string, GitFileStatus>,
  log: [] as GitLogEntry[],
  loading: false,
});

export async function refreshGitStatus() {
  if (!vaultState.path) return;
  gitState.loading = true;
  try {
    const result: GitStatusResult = await invoke('git_status', {
      vaultPath: vaultState.path,
    });
    gitState.info = result.info;
    gitState.files = result.files;
  } catch (e) {
    console.error('Failed to get git status:', e);
  } finally {
    gitState.loading = false;
  }
}

export async function refreshGitLog() {
  if (!vaultState.path || !gitState.info.is_repo) return;
  try {
    const entries: GitLogEntry[] = await invoke('git_log', {
      vaultPath: vaultState.path,
      maxCount: 20,
    });
    gitState.log = entries;
  } catch (e) {
    // No commits yet is fine
    gitState.log = [];
  }
}

export async function gitInit() {
  if (!vaultState.path) return;
  try {
    const info: GitRepoInfo = await invoke('git_init', {
      vaultPath: vaultState.path,
    });
    gitState.info = info;
    await refreshGitStatus();
  } catch (e) {
    console.error('Failed to init git repo:', e);
  }
}

export async function gitStage(filePaths: string[]) {
  if (!vaultState.path) return;
  try {
    await invoke('git_stage', {
      vaultPath: vaultState.path,
      filePaths,
    });
    await refreshGitStatus();
  } catch (e) {
    console.error('Failed to stage files:', e);
  }
}

export async function gitUnstage(filePaths: string[]) {
  if (!vaultState.path) return;
  try {
    await invoke('git_unstage', {
      vaultPath: vaultState.path,
      filePaths,
    });
    await refreshGitStatus();
  } catch (e) {
    console.error('Failed to unstage files:', e);
  }
}

export async function gitCommit(message: string) {
  if (!vaultState.path) return;
  try {
    await invoke('git_commit', {
      vaultPath: vaultState.path,
      message,
    });
    await refreshGitStatus();
    await refreshGitLog();
  } catch (e) {
    console.error('Failed to commit:', e);
    throw e;
  }
}

export function getFileStatus(filePath: string): GitFileStatus | null {
  // Normalize path separators for matching
  const normalized = filePath.replace(/\\/g, '/');
  return gitState.files[normalized] ?? null;
}

export interface BranchInfo {
  name: string;
  is_current: boolean;
  is_remote: boolean;
}

export async function listBranches(): Promise<BranchInfo[]> {
  if (!vaultState.path) return [];
  try {
    return await invoke('git_list_branches', { vaultPath: vaultState.path });
  } catch (e) {
    console.error('Failed to list branches:', e);
    return [];
  }
}

export async function checkoutBranch(branchName: string) {
  if (!vaultState.path) return;
  await invoke('git_checkout_branch', {
    vaultPath: vaultState.path,
    branchName,
  });
  await refreshGitStatus();
  await refreshGitLog();
}

export async function createBranch(branchName: string) {
  if (!vaultState.path) return;
  await invoke('git_create_branch', {
    vaultPath: vaultState.path,
    branchName,
  });
}

export async function gitPush(): Promise<string> {
  if (!vaultState.path) throw new Error('No vault open');
  const result: string = await invoke('git_push', { vaultPath: vaultState.path });
  await refreshGitStatus();
  return result;
}

export async function gitPull(): Promise<string> {
  if (!vaultState.path) throw new Error('No vault open');
  const result: string = await invoke('git_pull', { vaultPath: vaultState.path });
  await refreshGitStatus();
  await refreshGitLog();
  return result;
}
