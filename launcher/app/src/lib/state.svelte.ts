// App-wide reactive state (Svelte 5 runes) + small helpers.
import { api } from './api';

export type Theme = 'auto' | 'light' | 'dark' | 'xmas';

export const settings = $state({
  labsDir: '',
  theme: 'auto' as Theme,
  stopLabsOnExit: true,
  loaded: false
});

export interface Toast {
  id: number;
  kind: 'ok' | 'error';
  text: string;
}

export const toasts = $state<Toast[]>([]);
let nextToast = 1;

export function toast(kind: Toast['kind'], text: string): void {
  const id = nextToast++;
  toasts.push({ id, kind, text });
  setTimeout(() => {
    const index = toasts.findIndex((t) => t.id === id);
    if (index >= 0) toasts.splice(index, 1);
  }, 5000);
}

export function applyTheme(theme: Theme): void {
  if (typeof document === 'undefined') return;
  const root = document.documentElement;
  if (theme === 'auto') {
    root.removeAttribute('data-theme');
  } else {
    // 'light' | 'dark' | 'xmas' (xmas is the dark palette + snow + accents)
    root.setAttribute('data-theme', theme);
  }
  localStorage.setItem('bountylab.theme', theme);
}

export async function initSettings(): Promise<void> {
  if (settings.loaded) return;
  const savedDir = localStorage.getItem('bountylab.labsDir');
  const savedTheme = (localStorage.getItem('bountylab.theme') as Theme | null) ?? 'auto';
  settings.theme = savedTheme;
  settings.stopLabsOnExit = localStorage.getItem('bountylab.stopLabsOnExit') !== 'false';
  applyTheme(savedTheme);
  try {
    settings.labsDir = savedDir || (await api.defaultLabsDir());
  } catch {
    settings.labsDir = savedDir || '';
  }
  settings.loaded = true;
  api.setExitBehavior(settings.labsDir, settings.stopLabsOnExit).catch(() => {});
}

export function setLabsDir(dir: string): void {
  settings.labsDir = dir;
  localStorage.setItem('bountylab.labsDir', dir);
  api.setExitBehavior(dir, settings.stopLabsOnExit).catch(() => {});
}

/// Persist and forward the "stop labs when the app quits" preference.
export function setStopLabsOnExit(value: boolean): void {
  settings.stopLabsOnExit = value;
  localStorage.setItem('bountylab.stopLabsOnExit', String(value));
  api.setExitBehavior(settings.labsDir, value).catch(() => {});
}

export function setTheme(theme: Theme): void {
  settings.theme = theme;
  applyTheme(theme);
}

export function errorText(error: unknown): string {
  if (typeof error === 'string') return error;
  if (error instanceof Error) return error.message;
  return String(error);
}

export async function copy(text: string): Promise<void> {
  try {
    await navigator.clipboard.writeText(text);
    toast('ok', 'copied to clipboard');
  } catch {
    toast('error', 'could not copy');
  }
}
