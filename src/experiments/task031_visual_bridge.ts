/** Development-only visual fixture for the real App component in a browser.
 * It never enters a production build and never writes to the user's database. */
export function installTask031VisualBridge(scenario: string) {
  (window as Window & { __NOUS_VISUAL_FIXTURE__?: boolean }).__NOUS_VISUAL_FIXTURE__ = true;
  const params = new URLSearchParams(window.location.search);
  if (params.get('task031-theme') === 'dark') document.documentElement.dataset.task031Theme = 'dark';
  if (params.get('task031-motion') === 'reduce') document.documentElement.dataset.task031Motion = 'reduce';
  const now = Date.now();
  // Browser-only visual QA, never a native profile or semantic benchmark.
  const relationText='以前我觉得计划总是有效，现在我相信需要留有余地。';
  const relationSource='visual-relation-source';
  const materials=scenario==='source-relations'?[{source:{id:relationSource,text:relationText,submittedAtMs:now},wire:{sourceTurnId:relationSource,recommendedInteractionAction:'NO_QUESTION',items:[
    {id:'past',kind:'opinion',perspective:'user',modality:'reported',temporalScope:'past',meaning:'以前认为计划总是有效',support:{sourceTurnId:relationSource,excerpt:'以前我觉得计划总是有效'}},
    {id:'current',kind:'explicitBelief',perspective:'user',modality:'reported',temporalScope:'current',endorsement:'explicit',meaning:'现在相信需要留有余地',support:{sourceTurnId:relationSource,excerpt:'现在我相信需要留有余地'}}
  ],reportedRelations:[{fromItemId:'past',toItemId:'current',kind:'reportedChange',support:{sourceTurnId:relationSource,excerpt:relationText}}]}}]:[];
  let turns = scenario === 'empty' ? [] : [
    { id: 'visual-entry-2', text: '前几天想起去年那次决定。我还不能确定自己为什么犹豫，不过可以先把这件事留在这里。', submittedAtMs: now - 26 * 60 * 60_000 },
    { id: 'visual-entry-1', text: '今天我终于说出了那句一直没能说出口的话。之后没有立刻轻松，但我知道这是我自己的选择。', submittedAtMs: now - 35 * 60_000 },
  ];
  const emptyBeta = { format: 'BETA-v1', authority: 'QUALITY_DIAGNOSTIC_NOT_EVIDENCE', trainingData: false, runs: [], feedback: [] };
  const candidate = { candidateId: 'visual-candidate', version: 1, nodeId: 'visual-node', lifecycle: 'PENDING', validity: 'CURRENT', createdAt: now, updatedAt: now,
    content: { statement: '在几次重要选择里，你似乎更愿意先弄清自己的界限。', scope: { kind: 'POSSIBLE_RECURRING_PATTERN', context: '仅限于这些选择' }, reasoningProposalId: 'visual-reason', unknowns: ['其他情境是否也如此'], counterevidence: [], contextDifferences: [] } };
  const candidates = { format: 'CR-v1', revision: 0, nodes: [], versions: scenario === 'candidate' ? [candidate] : [] as typeof candidate[], reviews: [] };
  const version = { entryId: 'visual-self', versionId: 'visual-self-v1', version: 1, statement: '面对重要决定时，我需要一些时间确认自己的界限。', scope: '重要决定', temporalScope: { from: '2026-08-01', through: '2026-10-05' }, epistemicStatus: 'AUTHORIZED_CONTEXT_LIMITED_PROPOSITION', lifecycleStatus: scenario === 'review' ? 'REVIEW_REQUIRED' : 'ACTIVE', evidence: [], sourceCandidateRefs: [], authorizationId: 'visual-auth', createdAt: now, updatedAt: now, supersedes: null, supersededBy: null, relatedEntries: [], dependencyRefs: [], authoredSourceRefs: [] };
  const proposal = { id: 'visual-proposal', version: 1, revisionType: 'ADD', statement: version.statement, scope: version.scope, temporalScope: version.temporalScope, assessment: 'CONTEXT_SPECIFIC', status: 'PENDING', candidateId: null, candidateVersion: null, targetEntryId: null, targetVersion: null, evidence: [], unknowns: [], dependencyRefs: [], authoredSourceRefs: [], createdAt: now };
  const self = { format: 'SM-v1', revision: 0, proposals: scenario === 'update' ? [proposal] : [] as typeof proposal[], versions: ['model', 'review'].includes(scenario) ? [version] : [] as typeof version[], authorizations: [], authoredSources: [], events: [], relations: [] };
  const story = { onboardingVersion: 3, status: 'COMPLETED', currentQuestion: 4, revision: 1,
    answers: scenario === 'model' ? [{ questionKey: 'decision', sourceId: 'visual-story', text: '那次我决定先留在现在的城市，因为我想多陪伴家人。', revision: 1, supersedesSourceId: null }] : [],
    sourceIds: scenario === 'model' ? ['visual-story'] : [], summaryAuthority: 'EXPLICIT_USER_ONBOARDING_CONTEXT_ONLY', independentEvidence: false };
  const legacy = { onboardingVersion: 2, status: 'SKIPPED', currentQuestion: 4, revision: 0, answers: [], sourceIds: [], summaryAuthority: 'EXPLICIT_USER_ONBOARDING_CONTEXT_ONLY', independentEvidence: false };
  const invoke = async (command: string, args?: { request?: { id?: string; text?: string } }) => {
    switch (command) {
      case 'database_status': return { schemaVersion: 13 };
      case 'load_story_calibration': return structuredClone(story);
      case 'load_onboarding_calibration': return structuredClone(legacy);
      case 'load_raw_user_turns': return turns;
      case 'submit_experience_entry': {
        const source = { id: args?.request?.id ?? crypto.randomUUID(), text: args?.request?.text ?? '', submittedAtMs: Date.now() };
        turns = [...turns, source];
        if (scenario === 'candidate-appears') { candidates.versions = [candidate]; queueMicrotask(() => window.dispatchEvent(new Event('nous-candidate-changed'))); }
        return { source, persistence: 'saved', selfModelChanged: false, candidateCreated: false };
      }
      case 'delete_raw_user_turn': turns = turns.filter(turn => turn.id !== args?.request?.id); return undefined;
      case 'load_structured_history': return { contexts: [], standaloneObservations: [], standaloneThoughts: [] };
      case 'load_candidate_workspace': return structuredClone(candidates);
      case 'load_living_materials': return structuredClone(materials);
      case 'load_self_model_workspace': return structuredClone(self);
      case 'apply_self_model_operation': {
        if (scenario === 'update') { self.proposals[0].status = 'AUTHORIZED'; self.versions.push(version); self.revision++; }
        return structuredClone(self);
      }
      case 'load_beta_workspace': case 'recover_beta_pipeline': return emptyBeta;
      case 'automatic_understanding': return false;
      case 'advance_history_index': return 0;
      case 'semantic_provider_status': if (scenario === 'failure') throw Error('Visual fixture provider unavailable'); else return { status: 'NOT_CONFIGURED', configured: false };
      case 'select_semantic_provider_assets': if (scenario === 'loading') return new Promise(() => undefined); else throw Error('Visual fixture provider unavailable');
      default: throw Error(`Task031 visual fixture has no ${command}`);
    }
  };
  (window as unknown as Record<string, unknown>).__TAURI_INTERNALS__ = { invoke };
}
