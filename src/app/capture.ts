import { invokeSourceWrite } from "./native_interaction";
import type { RawUserTurn } from "./raw_user_turn";

export type SourceReceipt = Pick<RawUserTurn, "id" | "submittedAtMs" | "text">;

export interface CaptureDraftItem {
  key: string;
  text: string;
  useCurrentSource?: boolean;
}

export interface CaptureDraft {
  context: string;
  contextUsesCurrentSource?: boolean;
  observations: CaptureDraftItem[];
  thoughts: CaptureDraftItem[];
}

interface SituationCaptureInput {
  id: string;
  description: string;
  sources?: SourceReceipt[];
}

interface ObservationCaptureInput {
  id: string;
  content: string;
  sources?: SourceReceipt[];
}

interface ThoughtCaptureInput {
  id: string;
  content: string;
  sources?: SourceReceipt[];
}

export interface SaveStructuredCaptureRequest {
  situation: SituationCaptureInput | null;
  observations: ObservationCaptureInput[];
  thoughts: ThoughtCaptureInput[];
}

export interface SavedStructuredCapture {
  situation: { id: string; description: string } | null;
  observations: Array<{ id: string; situationId: string | null; content: string }>;
  thoughts: Array<{
    id: string;
    situationId: string | null;
    content: string;
    confidence: null;
  }>;
}

export interface StructuredCaptureCommandError {
  code: string;
  itemIndex: number | null;
}

type IdFactory = () => string;

export function hasSubstantiveCapture(draft: CaptureDraft): boolean {
  return (
    draft.context.trim().length > 0 ||
    draft.observations.some((item) => item.text.trim().length > 0) ||
    draft.thoughts.some((item) => item.text.trim().length > 0)
  );
}

export function hasBlankAddedItem(draft: CaptureDraft): boolean {
  return (
    draft.observations.some((item) => item.text.trim().length === 0) ||
    draft.thoughts.some((item) => item.text.trim().length === 0)
  );
}

export function buildSaveRequest(
  draft: CaptureDraft,
  createId: IdFactory = () => crypto.randomUUID(),
  currentSource?: SourceReceipt,
): SaveStructuredCaptureRequest {
  const sourcesFor = (selected?: boolean) => currentSource
    ? { sources: selected === false ? [] : [currentSource] }
    : {};
  return {
    situation:
      draft.context.trim().length > 0
        ? { id: createId(), description: draft.context, ...sourcesFor(draft.contextUsesCurrentSource) }
        : null,
    observations: draft.observations.map((item) => ({
      id: createId(),
      content: item.text,
      ...sourcesFor(item.useCurrentSource),
    })),
    thoughts: draft.thoughts.map((item) => ({
      id: createId(),
      content: item.text,
      ...sourcesFor(item.useCurrentSource),
    })),
  };
}

export async function saveStructuredCapture(
  request: SaveStructuredCaptureRequest,
): Promise<SavedStructuredCapture> {
  return invokeSourceWrite<SavedStructuredCapture>("save_structured_capture", { request });
}
