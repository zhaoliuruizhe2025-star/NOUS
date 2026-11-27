import { invoke } from "@tauri-apps/api/core";
import { invokeSourceWrite, nativeInteraction } from "./native_interaction";

export type PortabilityResult = { status: "completed" | "cancelled" };

export function exportUserData(): Promise<PortabilityResult> {
  return invoke<PortabilityResult>("export_user_data");
}

export function createDatabaseBackup(): Promise<PortabilityResult> {
  return invoke<PortabilityResult>("create_database_backup");
}

export type RestorePreview = { id: string; fileName: string; schemaVersion: number };
export type RestoreResult =
  | { status: "restored"; recoveryFile: string }
  | { status: "originalPreserved"; recoveryFile: string | null }
  | { status: "recoveryRequired"; recoveryFile: string };

export function selectBackupForRestore() {
  void nativeInteraction.initialize().catch(() => {});
  return invokeSourceWrite<RestorePreview | null>("select_backup_for_restore");
}

export function cancelBackupRestore(id: string) {
  return invoke<void>("cancel_backup_restore", { id });
}

export function restoreDatabaseBackup(id: string) {
  return invokeSourceWrite<RestoreResult>("restore_database_backup", { id, confirmed: true });
}

export function reopenAfterBackupRestore() {
  return invoke<void>("reopen_after_backup_restore");
}
