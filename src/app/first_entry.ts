/** Stores only whether the one-time visual introduction was completed. */
export const FIRST_ENTRY_KEY = 'nous:first-entry-complete:v1';

type EntryOverride = 'first' | 'returning' | null;

function devOverride(): EntryOverride {
  if (!import.meta.env.DEV) return null;
  if (!(window as Window & { __NOUS_VISUAL_FIXTURE__?: boolean }).__NOUS_VISUAL_FIXTURE__) return null;
  const value = new URLSearchParams(window.location.search).get('task031-entry');
  return value === 'first' || value === 'returning' ? value : null;
}

export function firstEntryCompleted(): boolean {
  const override = devOverride();
  if (override) return override === 'returning';
  try { return window.localStorage.getItem(FIRST_ENTRY_KEY) === '1'; }
  catch { return false; }
}

export function isFirstEntryPreview(): boolean {
  return devOverride() === 'first';
}

export function completeFirstEntry(): boolean {
  // A development preview can show either entry path without changing real state.
  if (devOverride()) return true;
  try { window.localStorage.setItem(FIRST_ENTRY_KEY, '1'); return true; }
  catch { return false; }
}
