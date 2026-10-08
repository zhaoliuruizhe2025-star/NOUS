// @vitest-environment jsdom
import { readFileSync } from 'node:fs';
import { invoke } from '@tauri-apps/api/core';
import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { App } from '../src/app/App';
import { FIRST_ENTRY_KEY } from '../src/app/first_entry';
import { getMessages } from '../src/i18n';
import { onboardingCopy } from '../src/components/onboarding_copy';

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }));
(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const copy = getMessages('en');
const emptyBeta = { format: 'BETA-v1', authority: 'QUALITY_DIAGNOSTIC_NOT_EVIDENCE', trainingData: false, runs: [], feedback: [] };
const emptySelf = { format: 'SM-v1', revision: 0, proposals: [], versions: [], authorizations: [], authoredSources: [], events: [], relations: [] };
const emptyCandidates = { format: 'CR-v1', revision: 0, nodes: [], versions: [], reviews: [] };
let container: HTMLDivElement;
let root: Root;
let rawTurns: Array<{ id: string; text: string; submittedAtMs: number }>;
let databaseGate: Promise<{ schemaVersion: number }> | null;

function button(label: string): HTMLButtonElement {
  const found = [...container.querySelectorAll('button')].find(node => node.textContent === label);
  if (!found) throw Error(`Missing button ${label}`);
  return found;
}

async function render() { await act(async () => root.render(<App />)); }
async function click(label: string) {
  await act(async () => button(label).dispatchEvent(new MouseEvent('click', { bubbles: true })));
}
async function typeInCapture(value: string) {
  const input = container.querySelector<HTMLTextAreaElement>('#natural-input');
  await act(async () => {
    const setter = Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, 'value')?.set;
    setter?.call(input, value);
    input?.dispatchEvent(new Event('input', { bubbles: true }));
  });
}

beforeEach(() => {
  (window as Window & { __NOUS_VISUAL_FIXTURE__?: boolean }).__NOUS_VISUAL_FIXTURE__ = true;
  vi.clearAllMocks();
  window.localStorage.clear();
  window.history.replaceState({}, '', '/');
  rawTurns = [];
  databaseGate = null;
  vi.mocked(invoke).mockImplementation(((command: string, args?: { request?: { id: string; text: string } }) => {
    switch (command) {
      case 'database_status': return databaseGate ?? Promise.resolve({ schemaVersion: 13 });
      case 'load_raw_user_turns': return Promise.resolve(rawTurns);
      case 'submit_experience_entry': {
        const source = { id: args?.request?.id ?? 'saved-id', text: args?.request?.text ?? '', submittedAtMs: Date.now() };
        rawTurns.push(source);
        return Promise.resolve({ source, persistence: 'saved', selfModelChanged: false, candidateCreated: false });
      }
      case 'automatic_understanding': return Promise.resolve(false);
      case 'load_beta_workspace': case 'recover_beta_pipeline': return Promise.resolve(emptyBeta);
      case 'advance_history_index': return Promise.resolve(0);
      case 'load_self_model_workspace': return Promise.resolve(emptySelf);
      case 'load_living_materials': return Promise.resolve([]);
      case 'load_candidate_workspace': return Promise.resolve(emptyCandidates);
      case 'load_structured_history': return Promise.resolve({ contexts: [], standaloneObservations: [], standaloneThoughts: [] });
      case 'semantic_provider_status': return Promise.resolve({ status: 'NOT_CONFIGURED', configured: false });
      default: throw Error(`Unexpected command ${command}`);
    }
  }) as typeof invoke);
  container = document.createElement('div');
  document.body.append(container);
  root = createRoot(container);
});

afterEach(async () => {
  delete (window as Window & { __NOUS_VISUAL_FIXTURE__?: boolean }).__NOUS_VISUAL_FIXTURE__;
  await act(async () => root.unmount());
  container.remove();
  window.history.replaceState({}, '', '/');
  window.localStorage.clear();
});

describe('Task031 entry and continuous space', () => {
  it('shows the one-time introduction, persists completion on entry, then skips it on the next launch', async () => {
    await render();
    expect(container.querySelector('.first-entry')?.textContent).toContain(copy.visual.firstEntry);
    expect(window.localStorage.getItem(FIRST_ENTRY_KEY)).toBeNull();
    const input = container.querySelector<HTMLTextAreaElement>('#natural-input');
    expect(input?.disabled).toBe(false);
    await act(async () => input?.focus());
    expect(window.localStorage.getItem(FIRST_ENTRY_KEY)).toBeNull();
    await typeInCapture('A moment I want to remember');
    expect(window.localStorage.getItem(FIRST_ENTRY_KEY)).toBe('1');
    expect(container.querySelector('.first-entry')).not.toBeNull(); // No layout jump during typing.
    await act(async () => root.unmount());
    root = createRoot(container);
    await render();
    expect(container.querySelector('.first-entry')).toBeNull();
    expect(container.querySelector('#natural-input')).not.toBeNull();
  });

  it('treats existing saved history as returning without replaying the first-time entry', async () => {
    rawTurns = [{ id: 'existing', text: 'Earlier experience', submittedAtMs: Date.now() }];
    await render();
    expect(container.querySelector('.first-entry')).toBeNull();
    expect(window.localStorage.getItem(FIRST_ENTRY_KEY)).toBe('1');
    expect(container.textContent).toContain(copy.visual.returning);
  });

  it('allows saving with no model configured, and a dev first-run preview leaves the durable marker alone', async () => {
    window.localStorage.setItem(FIRST_ENTRY_KEY, '1');
    window.history.replaceState({}, '', '/?task031-entry=first');
    await render();
    expect(container.querySelector('.calibration-space')?.textContent).toContain(onboardingCopy.en.introTitle);
    await click(onboardingCopy.en.skipAll);
    await click(onboardingCopy.en.enter);
    await typeInCapture('A moment I want to remember');
    expect(window.localStorage.getItem(FIRST_ENTRY_KEY)).toBe('1');
    await click(copy.capture.submitEntry);
    expect(vi.mocked(invoke).mock.calls.some(([command]) => command === 'submit_experience_entry')).toBe(true);
    expect(container.textContent).toContain(copy.capture.rawSaved);
    expect(vi.mocked(invoke).mock.calls.some(([command]) => command === 'select_semantic_provider_assets')).toBe(false);
  });

  it('previews first-run safely when the durable marker is absent', async () => {
    window.history.replaceState({}, '', '/?task031-entry=first');
    await render();
    await click(onboardingCopy.en.skipAll);
    await click(onboardingCopy.en.enter);
    await typeInCapture('A first note');
    expect(window.localStorage.getItem(FIRST_ENTRY_KEY)).toBeNull();
  });

  it('can preview first-run with existing records without deleting or reclassifying them', async () => {
    rawTurns = [{ id: 'existing', text: 'Earlier experience', submittedAtMs: Date.now() }];
    window.localStorage.setItem(FIRST_ENTRY_KEY, '1');
    window.history.replaceState({}, '', '/?task031-entry=first');
    await render();
    expect(container.querySelector('.calibration-space')?.textContent).toContain(onboardingCopy.en.introTitle);
    expect(rawTurns).toHaveLength(1);
    expect(window.localStorage.getItem(FIRST_ENTRY_KEY)).toBe('1');
  });

  it('keeps the real loading or error state visible until database readiness succeeds', async () => {
    let resolve!: (value: { schemaVersion: number }) => void;
    databaseGate = new Promise(value => { resolve = value; });
    await render();
    const canvas = container.querySelector('.ambient-canvas');
    expect(container.querySelector('.landing .database-status--initializing')).not.toBeNull();
    expect(container.querySelector('#natural-input')).toBeNull();
    await act(async () => resolve({ schemaVersion: 13 }));
    expect(container.querySelector('.landing')).toBeNull();
    expect(container.querySelector('#natural-input')).not.toBeNull();
    expect(container.querySelector('.ambient-canvas')).toBe(canvas);
  });

  it('does not present Home when database readiness fails', async () => {
    databaseGate = Promise.reject(new Error('database unavailable'));
    await render();
    expect(container.querySelector('.landing .database-status--error')).not.toBeNull();
    expect(container.querySelector('#natural-input')).toBeNull();
    expect(window.localStorage.getItem(FIRST_ENTRY_KEY)).toBeNull();
  });

  it('keeps one shell, canvas, navigation and content region across primary and Candidate scenes', async () => {
    window.localStorage.setItem(FIRST_ENTRY_KEY, '1');
    await render();
    const shell = container.querySelector('.app-shell');
    const canvas = container.querySelector('.ambient-canvas');
    const nav = container.querySelector('.view-switcher');
    const region = container.querySelector('.space-region');
    const removedCanvas: Node[] = [];
    const observer = new MutationObserver(records => records.forEach(record => removedCanvas.push(...[...record.removedNodes].filter(node => node === canvas))));
    observer.observe(container, { childList: true, subtree: true });
    await click(copy.navigation.today);
    await click(copy.navigation.self);
    await click(copy.visual.openPossibilities);
    await click(copy.product.self.back);
    await click(copy.visual.settings);
    await click(copy.visual.home);
    await Promise.resolve();
    observer.disconnect();
    expect(container.querySelector('.app-shell')).toBe(shell);
    expect(container.querySelector('.ambient-canvas')).toBe(canvas);
    expect(container.querySelector('.view-switcher')).toBe(nav);
    expect(container.querySelector('.space-region')).toBe(region);
    expect(container.querySelector('.landing')).toBeNull();
    expect(removedCanvas).toHaveLength(0);
  });

  it('uses no moving scene animation under reduced motion and CSS limits launch to short opacity', async () => {
    window.localStorage.setItem(FIRST_ENTRY_KEY, '1');
    const previous = window.matchMedia;
    const animate = vi.fn();
    window.matchMedia = vi.fn().mockReturnValue({ matches: true });
    HTMLElement.prototype.animate = animate;
    try {
      await render();
      await click(copy.navigation.today);
      expect(animate).not.toHaveBeenCalled();
      const css = readFileSync('src/styles/visual.css', 'utf8');
      expect(css).toMatch(/@media \(prefers-reduced-motion: reduce\)[\s\S]*\.wordmark, \.first-entry, \.calibration-space, \.space-scene, \.app-shell--ready \.space-region \{ animation: reduced-arrive 80ms/);
      expect(css).toMatch(/@keyframes reduced-arrive \{ from \{ opacity: \.85; \} to \{ opacity: 1; \} \}/);
      expect(css).toMatch(/@keyframes launch-settle \{ from \{ opacity: \.78; \} to \{ opacity: 1; \} \}/);
    } finally {
      window.matchMedia = previous;
      delete (HTMLElement.prototype as { animate?: unknown }).animate;
    }
  });

  it('keeps the double-click launcher aligned with the real Tauri dev script', () => {
    const scripts = JSON.parse(readFileSync('package.json', 'utf8')).scripts as Record<string, string>;
    const launcher = readFileSync('Start-NOUS.bat', 'utf8');
    expect(scripts['tauri:dev']).toBe('tauri dev --config src-tauri/tauri.dev.conf.json');
    const devConfig = JSON.parse(readFileSync('src-tauri/tauri.dev.conf.json', 'utf8'));
    const betaConfig = JSON.parse(readFileSync('src-tauri/tauri.conf.json', 'utf8'));
    expect(devConfig.identifier).toBe('com.nous.desktop');
    expect(betaConfig.identifier).toBe('com.nous.beta');
    expect(launcher).toContain('cd /d "%~dp0"');
    expect(launcher).toContain('call npm run tauri:dev');
    expect(launcher).toContain('if errorlevel 1 goto fail');
    expect(launcher).toContain('pause');
    expect(launcher).not.toMatch(/^\s*(?:call\s+)?npm\s+(?:ci|install)\b/im);
  });
});
