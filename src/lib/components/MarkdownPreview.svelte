<script lang="ts">
  import { marked } from 'marked';

  let { content = '' }: { content: string } = $props();

  const html = $derived.by(() => {
    try {
      return marked.parse(content, { async: false }) as string;
    } catch {
      return '<p>Error rendering preview</p>';
    }
  });
</script>

<div class="preview-pane">
  <div class="preview-header">
    <span>Preview</span>
  </div>
  <div class="preview-content">
    {@html html}
  </div>
</div>

<style>
  .preview-pane {
    display: flex;
    flex-direction: column;
    overflow: hidden;
    border-left: 1px solid var(--border-color);
    background: var(--bg-primary);
  }

  .preview-header {
    height: 32px;
    display: flex;
    align-items: center;
    padding: 0 12px;
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.3px;
    color: var(--text-muted);
    text-transform: uppercase;
    background: var(--bg-secondary);
    border-bottom: 1px solid var(--border-color);
    flex-shrink: 0;
  }

  .preview-content {
    flex: 1;
    overflow-y: auto;
    padding: 24px;
    font-family: var(--font-sans);
    font-size: 14px;
    line-height: 1.7;
    color: var(--text-primary);
  }

  .preview-content::-webkit-scrollbar {
    width: 6px;
  }

  .preview-content::-webkit-scrollbar-thumb {
    background: var(--bg-hover);
    border-radius: 3px;
  }

  /* Markdown styling */
  .preview-content :global(h1) {
    font-size: 2em;
    font-weight: 700;
    margin: 0 0 16px;
    padding-bottom: 8px;
    border-bottom: 1px solid var(--border-color);
    color: var(--text-primary);
  }

  .preview-content :global(h2) {
    font-size: 1.5em;
    font-weight: 600;
    margin: 24px 0 12px;
    padding-bottom: 6px;
    border-bottom: 1px solid var(--border-color);
    color: var(--text-primary);
  }

  .preview-content :global(h3) {
    font-size: 1.25em;
    font-weight: 600;
    margin: 20px 0 8px;
    color: var(--text-primary);
  }

  .preview-content :global(h4),
  .preview-content :global(h5),
  .preview-content :global(h6) {
    font-weight: 600;
    margin: 16px 0 8px;
    color: var(--text-primary);
  }

  .preview-content :global(p) {
    margin: 0 0 12px;
  }

  .preview-content :global(a) {
    color: var(--accent);
    text-decoration: none;
  }

  .preview-content :global(a:hover) {
    text-decoration: underline;
  }

  .preview-content :global(strong) {
    font-weight: 700;
  }

  .preview-content :global(code) {
    font-family: var(--font-mono);
    font-size: 0.9em;
    padding: 2px 6px;
    border-radius: 4px;
    background: var(--bg-surface);
  }

  .preview-content :global(pre) {
    margin: 0 0 16px;
    padding: 12px 16px;
    border-radius: 6px;
    background: var(--bg-surface);
    overflow-x: auto;
  }

  .preview-content :global(pre code) {
    padding: 0;
    background: none;
  }

  .preview-content :global(blockquote) {
    margin: 0 0 12px;
    padding: 4px 16px;
    border-left: 3px solid var(--accent);
    color: var(--text-muted);
    font-style: italic;
  }

  .preview-content :global(ul),
  .preview-content :global(ol) {
    margin: 0 0 12px;
    padding-left: 24px;
  }

  .preview-content :global(li) {
    margin: 4px 0;
  }

  .preview-content :global(hr) {
    border: none;
    border-top: 1px solid var(--border-color);
    margin: 24px 0;
  }

  .preview-content :global(table) {
    width: 100%;
    border-collapse: collapse;
    margin: 0 0 16px;
  }

  .preview-content :global(th),
  .preview-content :global(td) {
    padding: 8px 12px;
    border: 1px solid var(--border-color);
    text-align: left;
  }

  .preview-content :global(th) {
    background: var(--bg-surface);
    font-weight: 600;
  }

  .preview-content :global(img) {
    max-width: 100%;
    border-radius: 4px;
  }

  .preview-content :global(input[type="checkbox"]) {
    margin-right: 6px;
  }
</style>
