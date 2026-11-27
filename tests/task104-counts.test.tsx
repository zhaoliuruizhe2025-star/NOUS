// @vitest-environment jsdom
import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { invoke } from '@tauri-apps/api/core';
import { interactionBoundary } from '../src/app/interaction_boundary';
import type { RetrievedHistory } from '../src/app/historical_retrieval';
import type { LivingNode, LivingRelation } from '../src/app/living_self';
import { LivingSelfCanvas } from '../src/components/LivingSelfCanvas';
import { LocalConnections } from '../src/components/LocalConnections';
import { PeriodSynthesis } from '../src/components/PeriodSynthesis';
import { formatCount, getMessages } from '../src/i18n';

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }));
vi.mock('../src/components/ImmersiveSpace', () => ({ useSpaceNavigation: () => ({}) }));
vi.mock('../src/components/ClarificationInbox', () => ({ ClarificationInbox: () => null }));
vi.mock('three', () => { throw Error('WebGL is unavailable in jsdom'); });
(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let root: Root;
let container: HTMLDivElement;
beforeEach(() => {
  interactionBoundary.update('');
  container = document.createElement('div');
  document.body.append(container);
  root = createRoot(container);
});

it.each([
  [0, 0, '0 nodes · 0 connections'],
  [1, 0, '1 node · 0 connections'],
  [2, 1, '2 nodes · 1 connection'],
  [3, 2, '3 nodes · 2 connections'],
  [38, 37, '38 nodes · 37 connections'],
])('localizes immersive Space menu counts for %i nodes and %i connections', async (nodeCount, relationCount, english) => {
  const nodes: LivingNode[] = Array.from({ length: nodeCount }, (_, i) => ({
    id: String(i), kind: 'thought', title: 'Synthetic thought', statement: 'Synthetic thought',
    scope: '', status: '', sources: [], unknowns: [], time: '', target: 'understandings',
  }));
  const relations: LivingRelation[] = Array.from({ length: relationCount }, (_, i) => ({
    id: String(i), from: String(i), to: String(i + 1), kind: 'Synthetic connection',
    source: 'synthetic', sourceType: 'composition',
  }));
  for (const locale of ['en', 'zh-CN'] as const) {
    await act(async () => root.render(<LivingSelfCanvas nodes={nodes} relations={relations}
      locale={locale} immersive toolsOpen onSelect={() => {}}/>));
    const menu = container.querySelector('.space-menu[role="dialog"]');
    expect(menu?.querySelector('.living-finder > span')?.textContent).toBe(locale === 'en'
      ? english : `${nodeCount} 个节点 · ${relationCount} 条联系`);
  }
});
afterEach(async () => {
  await act(async () => root.unmount());
  container.remove();
});

it.each([0, 1, 2, 37])('uses the correct localized count at %i in Time Lens and Capture', async (count) => {
  const records = Array.from({ length: count }, (_, i) => ({
    id: String(i), text: 'Synthetic source', submittedAtMs: Date.now(),
  }));
  vi.mocked(invoke).mockImplementation(async (command) => {
    if (command === 'load_raw_user_turns') return records;
    if (command === 'load_candidate_workspace') return { nodes: [], versions: [] };
    if (command === 'load_self_model_workspace') return { authorizations: [], proposals: [], versions: [], events: [] };
    if (command === 'load_beta_workspace') return { runs: records.map(record => ({
      sourceId: record.id, state: 'FAILED_NON_FATAL', updatedAt: record.submittedAtMs,
    })) };
    throw Error(command);
  });
  // The diagnostic disclosure only consumes the result count when there is no Candidate.
  const results = Array.from({ length: count }, () => ({} as RetrievedHistory));
  for (const locale of ['en', 'zh-CN'] as const) {
    const messages = getMessages(locale);
    await act(async () => root.render(<div key={locale}>
      <PeriodSynthesis locale={locale}/>
      <LocalConnections locale={locale} messages={messages} receipt={{
        experienceSaved: true,
        result: { outcome: 'NO_CANDIDATE', connections: [], selfModelChanged: false },
        retrieval: { status: 'POTENTIALLY_RELEVANT_HISTORY', indexState: 'READY', pending: 0, results, trace: {} },
      }}/>
    </div>));
    const noun = count === 1 ? 'record' : 'records';
    expect(container.querySelector('.time-lens [role="status"]')?.textContent).toBe(
      locale === 'en' ? `${count} ${noun}` : `${count} 条记录`,
    );
    const capture = container.querySelector('.local-connections');
    if (count === 0) expect(capture?.querySelector('details')).toBeNull();
    else {
      expect(capture?.textContent).toContain(locale === 'en'
        ? `Found ${count} ${count === 1 ? 'experience' : 'experiences'} that may be worth revisiting. Finding ${count === 1 ? 'it' : 'them'}`
        : `找到了 ${count} 段可能值得回看的经历。`);
      expect(container.querySelector('.time-lens')?.textContent).toContain(locale === 'en'
        ? `Automatic understanding did not finish for ${count} ${noun}.`
        : `${count} 条记录的自动理解没有完成；原话已保存。`);
    }
    expect(formatCount(locale, count, messages.timeLens.questions)).toBe(locale === 'en'
      ? `${count} ${noun} ${count === 1 ? 'has' : 'have'} a question awaiting an answer`
      : `${count} 条记录还有问题待回答`);
  }
});
