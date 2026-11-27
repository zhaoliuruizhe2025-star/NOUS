import { invoke } from '@tauri-apps/api/core';

export type StructuredRecallKind = 'situation' | 'observation' | 'thought';
type RecallKind = 'raw' | StructuredRecallKind | 'decision' | 'outcome';

export type RecallTarget = { kind: RecallKind; id: string; revision: number };
export type RecallHit = RecallTarget & {
  status: 'original' | 'corrected' | 'historical';
  recordedAtMs: number;
  reportedDate: string | null;
  excerpt: string;
  omittedBefore: boolean;
  omittedAfter: boolean;
};
export type RecallResults = { hits: RecallHit[]; hasMore: boolean };

export type RecallMode = 'exact' | 'related';

export function searchSavedRecords(phrase: string, mode: RecallMode = 'exact') {
  const command = mode === 'related' ? 'search_related_saved_records' : 'search_saved_records';
  return invoke<RecallResults>(command, { phrase });
}
