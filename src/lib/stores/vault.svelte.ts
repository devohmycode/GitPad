export interface FileEntry {
  name: string;
  path: string;
  is_dir: boolean;
  children: FileEntry[] | null;
}

export const vaultState = $state({
  path: null as string | null,
  name: null as string | null,
  files: [] as FileEntry[],
});
