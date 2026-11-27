import { invokeSourceWrite } from "./native_interaction";
import { invoke } from "@tauri-apps/api/core";

export const ONBOARDING_VERSION = 2;
export const onboardingQuestionKeys = ["attention", "context", "misunderstood", "interaction"] as const;
export type OnboardingQuestionKey = (typeof onboardingQuestionKeys)[number];

export interface OnboardingAnswer {
  questionKey: OnboardingQuestionKey;
  sourceId: string;
  text: string;
  revision: number;
  origin: "USER_VOLUNTEERED_ONBOARDING_CONTEXT";
  supersedesSourceId: string | null;
}

export interface OnboardingWorkspace {
  onboardingVersion: number;
  status: "PENDING" | "IN_PROGRESS" | "COMPLETED" | "SKIPPED";
  currentQuestion: number;
  revision: number;
  answers: OnboardingAnswer[];
  sourceIds: string[];
  summaryAuthority: "EXPLICIT_USER_ONBOARDING_CONTEXT_ONLY";
  independentEvidence: false;
}

export function loadOnboardingCalibration() {
  return invoke<OnboardingWorkspace>("load_onboarding_calibration");
}

export function saveOnboardingAnswer(questionKey: OnboardingQuestionKey, text: string) {
  return invokeSourceWrite<OnboardingWorkspace>("save_onboarding_answer", {
    request: { questionKey, text, sourceId: crypto.randomUUID() },
  });
}

export function advanceOnboardingQuestion(questionKey: OnboardingQuestionKey, outcome: "SKIPPED" | "UNKNOWN") {
  return invokeSourceWrite<OnboardingWorkspace>("advance_onboarding_question", { request: { questionKey, outcome } });
}

export function finishOnboardingCalibration(outcome: "COMPLETED" | "SKIPPED") {
  return invokeSourceWrite<OnboardingWorkspace>("finish_onboarding_calibration", { request: { outcome } });
}

export function deleteOnboardingAnswer(questionKey: OnboardingQuestionKey) {
  return invokeSourceWrite<OnboardingWorkspace>("delete_onboarding_answer", { request: { questionKey } });
}

export function saveInteractionPreference(text: string) {
  return invokeSourceWrite<OnboardingWorkspace>('save_interaction_preference', { request: { questionKey: 'interaction', text, sourceId: crypto.randomUUID() } });
}

export function onboardingPreview(): "first" | "returning" | null {
  if (!import.meta.env.DEV) return null;
  // Only the explicitly labelled browser fixture may simulate onboarding in memory.
  // Native previews use the real database and never take this shortcut.
  if (!(window as Window & { __NOUS_VISUAL_FIXTURE__?: boolean }).__NOUS_VISUAL_FIXTURE__) return null;
  const value = new URLSearchParams(window.location.search).get("task031-entry");
  return value === "first" || value === "returning" ? value : null;
}

export function emptyPreviewWorkspace(): OnboardingWorkspace {
  return { onboardingVersion: ONBOARDING_VERSION, status: "PENDING", currentQuestion: 0, revision: 0, answers: [], sourceIds: [], summaryAuthority: "EXPLICIT_USER_ONBOARDING_CONTEXT_ONLY", independentEvidence: false };
}

export function onboardingNeedsCalibration(workspace: OnboardingWorkspace, preview: "first" | "returning" | null = null): boolean {
  return preview === "first" || (preview !== "returning" && (workspace.status === "PENDING" || workspace.status === "IN_PROGRESS"));
}
