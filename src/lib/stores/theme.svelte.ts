export type Theme = 'dark' | 'light';

function getInitialTheme(): Theme {
  if (typeof window !== 'undefined') {
    const saved = localStorage.getItem('gitpad-theme');
    if (saved === 'light' || saved === 'dark') return saved;
  }
  return 'dark';
}

export const themeState = $state({
  theme: getInitialTheme(),
});

export function toggleTheme() {
  themeState.theme = themeState.theme === 'dark' ? 'light' : 'dark';
  localStorage.setItem('gitpad-theme', themeState.theme);
  applyTheme(themeState.theme);
}

export function applyTheme(theme: Theme) {
  const root = document.documentElement;
  if (theme === 'light') {
    root.style.setProperty('--bg-primary', '#eff1f5');
    root.style.setProperty('--bg-secondary', '#e6e9ef');
    root.style.setProperty('--bg-surface', '#ccd0da');
    root.style.setProperty('--bg-hover', '#bcc0cc');
    root.style.setProperty('--text-primary', '#4c4f69');
    root.style.setProperty('--text-secondary', '#5c5f77');
    root.style.setProperty('--text-muted', '#8c8fa1');
    root.style.setProperty('--border-color', '#ccd0da');
    root.style.setProperty('--accent', '#1e66f5');
    root.style.setProperty('--accent-hover', '#209fb5');
    root.style.setProperty('--git-modified', '#df8e1d');
    root.style.setProperty('--git-added', '#40a02b');
    root.style.setProperty('--git-deleted', '#d20f39');
    root.style.setProperty('--git-renamed', '#1e66f5');
    root.style.setProperty('--git-untracked', '#5c5f77');
    root.style.setProperty('--git-conflicted', '#d20f39');
    root.style.setProperty('--git-staged', '#40a02b');
  } else {
    root.style.setProperty('--bg-primary', '#1e1e2e');
    root.style.setProperty('--bg-secondary', '#181825');
    root.style.setProperty('--bg-surface', '#313244');
    root.style.setProperty('--bg-hover', '#45475a');
    root.style.setProperty('--text-primary', '#cdd6f4');
    root.style.setProperty('--text-secondary', '#a6adc8');
    root.style.setProperty('--text-muted', '#6c7086');
    root.style.setProperty('--border-color', '#45475a');
    root.style.setProperty('--accent', '#89b4fa');
    root.style.setProperty('--accent-hover', '#74c7ec');
    root.style.setProperty('--git-modified', '#f9e2af');
    root.style.setProperty('--git-added', '#a6e3a1');
    root.style.setProperty('--git-deleted', '#f38ba8');
    root.style.setProperty('--git-renamed', '#89b4fa');
    root.style.setProperty('--git-untracked', '#a6adc8');
    root.style.setProperty('--git-conflicted', '#f38ba8');
    root.style.setProperty('--git-staged', '#a6e3a1');
  }
}
