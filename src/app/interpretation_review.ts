import { invoke } from '@tauri-apps/api/core';
import type { LivingGraph, LivingNode } from './living_self';
export type ReadingCategory = 'unknown' | 'thought' | 'opinion' | 'belief' | 'portrait';
export interface InterpretationReview {
  nodeId: string; revision: number; sourceId: string; sourceText: string;
  originalStatement: string; statement: string; category: ReadingCategory;
  action: 'CONFIRM' | 'CORRECT' | 'REJECT' | 'RECLASSIFY'; createdAtMs: number;
}
export const loadInterpretationReviews = () => invoke<InterpretationReview[]>('load_interpretation_reviews');
export const reviewInterpretation = (node: LivingNode, history: InterpretationReview[], action: InterpretationReview['action'], statement: string, category: ReadingCategory) => {
  const previous = history.filter(r => r.nodeId === node.id).slice(-1)[0];
  return invoke<InterpretationReview[]>('review_interpretation', { request: {
    nodeId: node.id, sourceId: node.sources[0].id, expectedSourceText: node.sources[0].text,
    expectedRevision: previous?.revision ?? 0, originalStatement: previous?.originalStatement ?? node.statement,
    statement, category, action,
  } });
};
/** Native feedback has priority over machine display projection. Never becomes evidence. */
export function applyInterpretationReviews(graph: LivingGraph, reviews: InterpretationReview[], showRejected = false): LivingGraph {
  const latest = new Map<string, InterpretationReview>();
  for (const r of reviews) if (r.revision > (latest.get(r.nodeId)?.revision ?? 0)) latest.set(r.nodeId, r);
  const nodes = new Map(graph.nodes.map(n => [n.id, n]));
  for (const r of latest.values()) {
    if (r.action === 'REJECT' && !showRejected) { nodes.delete(r.nodeId); continue; }
    const old = nodes.get(r.nodeId);
    nodes.set(r.nodeId, { ...old, id: r.nodeId, kind: r.category, title: r.statement.length > 48 ? r.statement.slice(0,48) + '…' : r.statement,
      statement: r.statement, scope: old?.scope ?? '', status: '', sources: [{ id: r.sourceId, text: r.sourceText, role: 'statement', current: true }],
      unknowns: [], time: old?.time ?? '', target: r.nodeId.startsWith('portrait:') ? 'onboarding' : 'saved', review: r,
    });
  }
  // A changed endpoint cannot silently inherit the old semantic relation.
  const changed = new Set(reviews.filter(r => r.action === 'CORRECT' || r.action === 'REJECT').map(r => r.nodeId));
  // Native review invalidates the whole source extraction, including on reclassification.
  // Keep sibling nodes inspectable; no old sibling relation can evade that quarantine.
  const challengedSources = new Set(reviews.filter(r => r.action !== 'CONFIRM').map(r => r.sourceId));
  return { nodes: [...nodes.values()], relations: graph.relations.filter(r => nodes.has(r.from) && nodes.has(r.to) && !(r.sourceId && challengedSources.has(r.sourceId)) && !changed.has(r.from) && !changed.has(r.to)) };
}
