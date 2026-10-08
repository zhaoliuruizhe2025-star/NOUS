import { invoke } from '@tauri-apps/api/core';

export interface LocalAiSetupPlan {
  supported: boolean;
  reason?: string;
  modelBytes: number;
  runtimeBytes: number;
  requiredFreeBytes: number;
  availableDiskBytes: number;
  gpuName?: string;
  vramMib?: number;
  modelPresent: boolean;
  runtimePresent: boolean;
}
export interface LocalAiSetupStatus {
  stage: 'IDLE'|'CHECKING'|'DOWNLOADING_MODEL'|'DOWNLOADING_RUNTIME'|'VERIFYING'|'EXTRACTING'|'CONFIGURING'|'STARTING'|'READY'|'FAILED'|'CANCELLED';
  downloadedBytes: number;
  totalBytes: number;
  error?: string;
}
export const localAiSetupPlan = () => invoke<LocalAiSetupPlan>('local_ai_setup_plan');
export const localAiSetupStatus = () => invoke<LocalAiSetupStatus>('local_ai_setup_status');
export const startLocalAiSetup = () => invoke<void>('start_local_ai_setup');
export const cancelLocalAiSetup = () => invoke<void>('cancel_local_ai_setup');
export const acknowledgeLocalAiSetup = () => invoke<void>('acknowledge_local_ai_setup');
