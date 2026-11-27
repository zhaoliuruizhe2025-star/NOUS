import { invokeSourceWrite } from "./native_interaction";
import { invoke } from "@tauri-apps/api/core";

export interface RawUserTurn {
  id: string;
  text: string;
  submittedAtMs: number;
}

export interface RawUserTurnCommandError {
  code: string;
}

export function submitRawUserTurn(id: string, text: string): Promise<RawUserTurn> {
  return invokeSourceWrite<RawUserTurn>("submit_raw_user_turn", { request: { id, text } });
}

export function loadRawUserTurns(): Promise<RawUserTurn[]> {
  return invoke<RawUserTurn[]>("load_raw_user_turns");
}

export function deleteRawUserTurn(id: string): Promise<void> {
  return invoke<void>("delete_raw_user_turn", { request: { id } });
}
