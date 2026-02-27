import { EditorView } from '@codemirror/view';
import { HighlightStyle, syntaxHighlighting } from '@codemirror/language';
import { tags } from '@lezer/highlight';

const bg = {
  primary: '#1e1e2e',
  secondary: '#181825',
  surface: '#313244',
  hover: '#45475a',
};

const fg = {
  primary: '#cdd6f4',
  secondary: '#a6adc8',
  muted: '#6c7086',
};

const accent = {
  blue: '#89b4fa',
  green: '#a6e3a1',
  red: '#f38ba8',
  yellow: '#f9e2af',
  mauve: '#cba6f7',
  peach: '#fab387',
  teal: '#94e2d5',
  pink: '#f5c2e7',
  sky: '#89dceb',
};

export const gitpadTheme = EditorView.theme(
  {
    '&': {
      height: '100%',
      background: bg.primary,
      color: fg.primary,
    },
    '.cm-scroller': {
      overflow: 'auto',
      fontFamily: "'JetBrains Mono', 'Cascadia Code', 'Fira Code', monospace",
      fontSize: '14px',
      lineHeight: '1.6',
    },
    '.cm-content': {
      caretColor: accent.blue,
      padding: '8px 0',
    },
    '&.cm-focused .cm-cursor': {
      borderLeftColor: accent.blue,
      borderLeftWidth: '2px',
    },
    '.cm-gutters': {
      background: bg.primary,
      color: fg.muted,
      border: 'none',
      paddingRight: '8px',
    },
    '.cm-lineNumbers .cm-gutterElement': {
      minWidth: '3em',
      padding: '0 8px 0 16px',
    },
    '.cm-activeLineGutter': {
      background: bg.surface,
      color: fg.primary,
    },
    '.cm-activeLine': {
      background: `${bg.surface}50`,
    },
    '&.cm-focused .cm-activeLine': {
      background: `${bg.surface}80`,
    },
    '.cm-selectionBackground': {
      background: `${accent.blue}30`,
    },
    '&.cm-focused .cm-selectionBackground': {
      background: `${accent.blue}40`,
    },
    '.cm-foldGutter .cm-gutterElement': {
      color: fg.muted,
      cursor: 'pointer',
      transition: 'color 0.15s',
    },
    '.cm-foldGutter .cm-gutterElement:hover': {
      color: fg.primary,
    },
    '.cm-foldPlaceholder': {
      background: bg.surface,
      border: `1px solid ${bg.hover}`,
      color: fg.muted,
      padding: '0 6px',
      borderRadius: '3px',
      margin: '0 4px',
    },
    '.cm-matchingBracket': {
      background: `${accent.blue}30`,
      outline: `1px solid ${accent.blue}60`,
    },
    '.cm-searchMatch': {
      background: `${accent.yellow}30`,
      outline: `1px solid ${accent.yellow}60`,
    },
    '.cm-searchMatch.cm-searchMatch-selected': {
      background: `${accent.yellow}50`,
    },
    '.cm-tooltip': {
      background: bg.secondary,
      border: `1px solid ${bg.hover}`,
      color: fg.primary,
      borderRadius: '6px',
      boxShadow: '0 4px 12px rgba(0,0,0,0.3)',
    },
    '.cm-tooltip-autocomplete > ul > li': {
      padding: '4px 8px',
    },
    '.cm-tooltip-autocomplete > ul > li[aria-selected]': {
      background: bg.surface,
      color: fg.primary,
    },
    '.cm-panels': {
      background: bg.secondary,
      color: fg.primary,
    },
    '.cm-panels.cm-panels-top': {
      borderBottom: `1px solid ${bg.hover}`,
    },
    '.cm-panel.cm-search': {
      padding: '8px 12px',
    },
    '.cm-panel.cm-search input, .cm-panel.cm-search button': {
      background: bg.surface,
      color: fg.primary,
      border: `1px solid ${bg.hover}`,
      borderRadius: '4px',
      padding: '4px 8px',
    },
  },
  { dark: true }
);

export const gitpadHighlighting = syntaxHighlighting(
  HighlightStyle.define([
    // Headings - bold with increasing accent
    { tag: tags.heading1, color: accent.red, fontWeight: '700', fontSize: '1.4em' },
    { tag: tags.heading2, color: accent.mauve, fontWeight: '700', fontSize: '1.2em' },
    { tag: tags.heading3, color: accent.blue, fontWeight: '600', fontSize: '1.1em' },
    { tag: tags.heading4, color: accent.teal, fontWeight: '600' },
    { tag: tags.heading5, color: accent.green, fontWeight: '600' },
    { tag: tags.heading6, color: accent.peach, fontWeight: '600' },

    // Emphasis
    { tag: tags.emphasis, color: accent.pink, fontStyle: 'italic' },
    { tag: tags.strong, color: accent.peach, fontWeight: '700' },
    { tag: tags.strikethrough, color: fg.muted, textDecoration: 'line-through' },

    // Links
    { tag: tags.link, color: accent.blue, textDecoration: 'underline' },
    { tag: tags.url, color: accent.sky },

    // Code
    { tag: tags.monospace, color: accent.green, fontFamily: 'inherit' },

    // Lists
    { tag: tags.list, color: accent.blue },

    // Quotes
    { tag: tags.quote, color: fg.secondary, fontStyle: 'italic' },

    // Meta / markup characters (# * - etc.)
    { tag: tags.processingInstruction, color: fg.muted },
    { tag: tags.meta, color: fg.muted },

    // Code block languages
    { tag: tags.labelName, color: accent.teal },

    // Generic syntax highlighting for fenced code blocks
    { tag: tags.keyword, color: accent.mauve },
    { tag: tags.operator, color: accent.sky },
    { tag: tags.string, color: accent.green },
    { tag: tags.number, color: accent.peach },
    { tag: tags.bool, color: accent.peach },
    { tag: tags.variableName, color: fg.primary },
    { tag: tags.function(tags.variableName), color: accent.blue },
    { tag: tags.definition(tags.variableName), color: accent.blue },
    { tag: tags.propertyName, color: accent.blue },
    { tag: tags.comment, color: fg.muted, fontStyle: 'italic' },
    { tag: tags.typeName, color: accent.yellow },
    { tag: tags.className, color: accent.yellow },
    { tag: tags.tagName, color: accent.red },
    { tag: tags.attributeName, color: accent.blue },
    { tag: tags.attributeValue, color: accent.green },
    { tag: tags.regexp, color: accent.red },
    { tag: tags.escape, color: accent.pink },
    { tag: tags.invalid, color: accent.red, textDecoration: 'underline wavy' },
  ])
);
