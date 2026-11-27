import { invokeSourceWrite } from "./native_interaction";
import type { RawUserTurn } from "./raw_user_turn";

/** A committed source receipt, not an interpretation or a model proposal. */
export interface SavedExperienceEntry {
  source: RawUserTurn;
  persistence: "saved";
  selfModelChanged: false;
  candidateCreated: false;
}

export async function submitExperienceEntry(
  id: string,
  text: string,
): Promise<SavedExperienceEntry> {
  if (!id.trim() || !text.trim()) throw { code: "invalidTurn" };
  const result = await invokeSourceWrite<SavedExperienceEntry>("submit_experience_entry", {
    request: { id, text },
  });
  // A malformed/lost receipt is not confirmed success. Keep the original ID/text
  // for reconciliation through the native operation's idempotent retry.
  if (
    result?.persistence !== "saved" ||
    result.selfModelChanged !== false ||
    result.candidateCreated !== false ||
    result.source?.id !== id ||
    result.source.text !== text ||
    !Number.isSafeInteger(result.source.submittedAtMs) ||
    result.source.submittedAtMs < 0
  ) throw { code: "invalidReceipt" };
  return result;
}
