import { coreClarification } from './clarification_decision';
import { invoke } from '@tauri-apps/api/core';
import { createSemanticIntake, type IntakeResult } from './semantic_intake';
import type { IntakeContext, SemanticProvider } from './semantic_intake_contract';
import { adaptSemanticWire, type AdaptedProposal } from './semantic_wire_v3';
import type { RawUserTurn } from './raw_user_turn';
import { submitExperienceEntry, type SavedExperienceEntry } from './experience_entry';

export type ProviderStatus = 'NOT_CONFIGURED' | 'STARTING' | 'READY' | 'BUSY' |
  'UNAVAILABLE' | 'TIMED_OUT' | 'INVALID_RESULT' | 'FAILED' | 'CANCELLED';
export interface ProviderSnapshot {
  status: ProviderStatus;
  configured: boolean;
  available?: boolean;
  identity?: Record<string, unknown>;
  diagnostic?: string;
}
export interface NativeSemanticResponse {
  status: ProviderStatus;
  rawOutput?: string;
  rawHttpResponse?: string;
  semanticSafety?: unknown;
  providerInput?: unknown;
  requestSubmitted?: boolean;
  identity?: Record<string, unknown>;
  diagnostic?: string;
}
export interface SemanticTrace {
  kind: 'SEMANTIC_PROPOSAL';
  authority: 'UNCONFIRMED';
  retention: 'SESSION_ONLY';
  adapterVersion: 'SP-APP-v3.1-INTEGRATION';
  contractVersion: 'SP-WIRE-v3';
  source: RawUserTurn;
  requestedContext?: IntakeContext;
  providerInput?: unknown;
  requestSubmitted?: boolean;
  originalProviderOutput?: string;
  rawHttpResponse?: string;
  semanticSafety?: unknown;
  runtimeIdentity?: Record<string, unknown>;
  adapted?: AdaptedProposal;
  validation: { state: 'NOT_RUN' | 'VALID' | 'INVALID'; reason?: string };
  guard?: { evaluated: boolean; action: string; reason: string };
  intakeStatus?: string;
  fallback: boolean;
  providerStatus: ProviderStatus;
}
export interface ExperimentalIntakeResult {
  experienceSaved: true;
  semanticUnderstandingAvailable: boolean;
  intake: IntakeResult;
  trace: SemanticTrace;
}
export const providerStatus = () => invoke<ProviderSnapshot>('semantic_provider_status');
export const selectProviderAssets = () => invoke<ProviderSnapshot>('select_semantic_provider_assets');
export const unloadProvider = () => invoke<ProviderSnapshot>('unload_semantic_provider');

export interface SemanticTransport {
  generate(request: { requestId: string; source: RawUserTurn; context: IntakeContext }): Promise<NativeSemanticResponse>;
  cancel(requestId: string): Promise<unknown>;
}
const nativeTransport: SemanticTransport = {
  generate: request => invoke('request_semantic_proposal', { request }),
  cancel: requestId => invoke('cancel_semantic_proposal', { requestId }),
};
interface InterpretationOptions {
  signal?: AbortSignal;
  transport?: SemanticTransport;
  loadSources?: () => Promise<RawUserTurn[]>;
  deadlineMs?: number;
}

/** Caller-owned entry-session memory, not a global transcript or durable fact. */
export async function interpretSavedExperience(
  receipt: SavedExperienceEntry,
  getContext: () => IntakeContext,
  options: InterpretationOptions = {},
): Promise<ExperimentalIntakeResult> {
  const transport = options.transport ?? nativeTransport;
  const trace: SemanticTrace = {
    kind: 'SEMANTIC_PROPOSAL', authority: 'UNCONFIRMED', retention: 'SESSION_ONLY',
    adapterVersion: 'SP-APP-v3.1-INTEGRATION', contractVersion: 'SP-WIRE-v3',
    source: structuredClone(receipt.source), validation: { state: 'NOT_RUN' },
    fallback: true, providerStatus: 'NOT_CONFIGURED',
  };
  const requestId = crypto.randomUUID();
  const provider: SemanticProvider = {
    assessRawTurn: async (input, signal) => {
      if (signal.aborted) throw Error('CANCELLED');
      trace.requestedContext = structuredClone(input.context!);
      const cancel = () => { void transport.cancel(requestId).catch(() => undefined); };
      signal.addEventListener('abort', cancel, { once: true });
      let responded = false;
      try {
        const response = await transport.generate({
          requestId, source: structuredClone(input.source), context: structuredClone(input.context!),
        });
        responded = true;
        if (signal.aborted) throw Error('CANCELLED');
        trace.providerStatus = response.status;
        trace.providerInput = response.providerInput;
        trace.requestSubmitted = response.requestSubmitted;
        trace.runtimeIdentity = response.identity;
        trace.originalProviderOutput = response.rawOutput;
        trace.rawHttpResponse = response.rawHttpResponse;
        trace.semanticSafety = response.semanticSafety;
        if (response.status !== 'READY') {
          trace.validation.reason = response.diagnostic ?? response.status;
          throw Error(response.status);
        }
        try {
          const parsed: unknown = JSON.parse(response.rawOutput!);
          trace.adapted = adaptSemanticWire(parsed, input.source, { requireGroundedStop: true });
          trace.validation = { state: 'VALID' };
          return coreClarification(trace.adapted, /[\u4e00-\u9fff]/u.test(input.source.text) ? 'zh-CN' : 'en');
        } catch (error) {
          trace.providerStatus = 'INVALID_RESULT';
          trace.validation = { state: 'INVALID', reason: String(error) };
          throw error;
        }
      } catch (error) {
        if (!responded && !signal.aborted) {
          trace.providerStatus = 'FAILED';
          trace.validation.reason = String(error);
        }
        throw error;
      } finally {
        signal.removeEventListener('abort', cancel);
      }
    },
  };
  const intake = await createSemanticIntake({
    provider, loadSources: options.loadSources, deadlineMs: options.deadlineMs ?? 180000,
  })(receipt.source.id, getContext, options.signal);
  trace.guard = { evaluated: intake.status === 'ASSESSED', action: intake.action, reason: intake.reason };
  trace.intakeStatus = intake.status;
  trace.fallback = intake.status !== 'ASSESSED';
  if (intake.status === 'TIMED_OUT' || intake.status === 'CANCELLED') trace.providerStatus = intake.status;
  return { experienceSaved: true, semanticUnderstandingAvailable: intake.status === 'ASSESSED', intake, trace };
}

/** Commit first; onSaved is called before requesting any semantic interpretation. */
export async function saveThenInterpret(
  id: string,
  text: string,
  getContext: () => IntakeContext,
  options: InterpretationOptions & {
    save?: (id: string, text: string) => Promise<SavedExperienceEntry>;
    onSaved?: (receipt: SavedExperienceEntry) => void;
  } = {},
) {
  const receipt = await (options.save ?? submitExperienceEntry)(id, text);
  options.onSaved?.(receipt);
  return interpretSavedExperience(receipt, getContext, options);
}
