// Desktop-app polish: behave like an app, not a browser tab.
//
// - no Chromium context menu (Back / Refresh / Print / Save as …);
//   inputs and textareas keep theirs so paste/copy still works
// - http(s) links open in the real browser instead of navigating the
//   WebView (which has no back button)
import { openUrl } from '@tauri-apps/plugin-opener';
import { errorText, toast } from './state.svelte';

export function installDesktopBehavior(): () => void {
  const onContextMenu = (event: MouseEvent) => {
    const target = event.target as HTMLElement | null;
    const editable = target?.closest('input, textarea, [contenteditable="true"]');
    if (!editable) event.preventDefault();
  };

  const onClick = (event: MouseEvent) => {
    const target = event.target as HTMLElement | null;
    const anchor = target?.closest('a');
    if (!anchor) return;
    const href = anchor.getAttribute('href') ?? '';
    if (/^https?:\/\//i.test(href)) {
      event.preventDefault();
      openUrl(href).catch((e: unknown) => toast('error', errorText(e)));
    }
  };

  document.addEventListener('contextmenu', onContextMenu);
  document.addEventListener('click', onClick);
  return () => {
    document.removeEventListener('contextmenu', onContextMenu);
    document.removeEventListener('click', onClick);
  };
}
