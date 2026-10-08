import type { NodeKind, Validity } from './candidate_reasoning_contract';

export interface DerivedNode {
  id: string;
  kind: NodeKind;
  dependencies: string[];
  auditLinks: string[];
  createdAt: number;
  validity: Validity;
  payload?: unknown;
  invalidatedBy?: string;
}

/** Session-owned DAG. Only existing current parents are permitted, preventing
 * forward references/cycles and deriving new results from invalidated parents. */
export class DerivedProvenance {
  private nodes = new Map<string, DerivedNode>();
  private next = 0;
  revision = 0;
  constructor(private clock: () => number = Date.now) {}

  add(kind: NodeKind, payload: unknown, dependencies: string[] = [], id = `${kind}:${++this.next}`, auditLinks: string[] = []): string {
    if (!id.trim() || this.nodes.has(id) || new Set(dependencies).size !== dependencies.length) throw Error('Duplicate node/reference');
    if (dependencies.some(p => this.nodes.get(p)?.validity !== 'CURRENT')) throw Error('Missing or invalid dependency');
    if (auditLinks.some(p => !this.nodes.has(p))) throw Error('Missing audit reference');
    const createdAt = this.clock();
    if (!Number.isSafeInteger(createdAt) || createdAt < 0) throw Error('Invalid recording time');
    const copy = structuredClone(payload);
    if (copy && typeof copy === 'object' && !Array.isArray(copy)) {
      const object = copy as Record<string, unknown>;
      if (object.id === '') object.id = id;
      if (object.candidateId === '') object.candidateId = id;
    }
    this.nodes.set(id, { id, kind, payload: copy, dependencies: [...dependencies], auditLinks: [...auditLinks], createdAt, validity: 'CURRENT' });
    this.revision++;
    return id;
  }

  get(id: string): DerivedNode | undefined {
    const node = this.nodes.get(id);
    return node && structuredClone(node);
  }

  read<T>(id: string, kind: NodeKind): T {
    const node = this.nodes.get(id);
    if (node?.kind !== kind || node.validity !== 'CURRENT' || node.payload === undefined) throw Error('Non-current derived content');
    return structuredClone(node.payload) as T;
  }

  /** Content-free graph metadata is available even after payload purging. */
  list(): DerivedNode[] { return [...this.nodes.values()].map(node => structuredClone(node)); }

  updateReview(id: string, status: string): void {
    const node = this.nodes.get(id);
    if (node?.kind !== 'CANDIDATE' || node.validity !== 'CURRENT') throw Error('Candidate is not current');
    node.payload = { ...(node.payload as Record<string, unknown>), userReviewStatus: status };
    this.revision++;
  }

  invalidate(id: string, cause: string, purge = false): string[] {
    if (!this.nodes.has(id)) throw Error('Unknown invalidation target');
    const affected = new Set([id]);
    for (;;) {
      const previous = affected.size;
      for (const node of this.nodes.values()) {
        if ([...node.dependencies, ...node.auditLinks].some(p => affected.has(p))) affected.add(node.id);
      }
      if (previous === affected.size) break;
    }
    for (const target of affected) {
      const node = this.nodes.get(target)!;
      node.validity = purge || node.validity === 'INVALIDATED' ? 'INVALIDATED' : 'STALE';
      node.invalidatedBy = cause;
      if (purge) delete node.payload;
    }
    this.revision++;
    return [...affected];
  }
}
