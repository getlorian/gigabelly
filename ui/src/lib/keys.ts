/** Keyboard shortcuts. None removes anything directly; removal always asks for confirmation. */
import { tick } from 'svelte';
import { api } from './api';
import { app, attempt, busy, go, onMac, openPlan, scan, selection } from './state.svelte';

const typing = (e: Element | null) => !!e?.matches('input:not([type=checkbox]), textarea');

export async function press(e: KeyboardEvent) {
  // The sheet and the menu handle their own keys.
  if (e.isComposing || app.welcome || app.menu || document.querySelector('dialog[open]')) return;
  const mod = onMac() ? e.metaKey : e.ctrlKey;
  const here = document.activeElement;
  if (mod && !e.altKey && !e.shiftKey) {
    const does = {
      f: () => {
        if (app.view !== 'map') go('map');
        app.find++;
      },
      r: () => {
        if (!app.overview || busy() || e.repeat) return;
        go('check');
        scan({ type: 'again' });
      },
      ',': () => go('prefs'),
      backspace: () => openPlan([...selection.keys()]),
    }[e.key.toLowerCase()];
    // In a text field, Backspace edits the text.
    if (!does || (e.key === 'Backspace' && typing(here))) return;
    e.preventDefault();
    does();
    return;
  }
  if (mod || e.altKey || typing(here)) return;
  const onRow = !!here?.matches('[data-row]');
  if (e.key === ' ' && onMac() && app.hot && (onRow || here === document.body)) {
    e.preventDefault();
    if (!e.repeat) attempt(api.preview(app.hot.id));
  } else if (e.key === 'Escape') {
    selection.clear();
  } else if (onRow && (e.key === 'ArrowDown' || e.key === 'ArrowUp')) {
    e.preventDefault();
    const rows = [...document.querySelectorAll<HTMLElement>('main [data-row]')];
    rows[rows.indexOf(here as HTMLElement) + (e.key === 'ArrowDown' ? 1 : -1)]?.focus();
    await tick();
    document.activeElement?.scrollIntoView({ block: 'nearest' });
  }
}
