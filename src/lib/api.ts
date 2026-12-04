// Typed wrappers around Tauri invoke() and event listeners, so components never call IPC directly.
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { Posture, Response, Settings, Status } from "./types";

export const getStatus = () => invoke<Status>("get_status");

/** Rejects with a message string if the scheduler cannot start. */
export const start = (posture: Posture | null) =>
  invoke<void>("start", { posture });

export const stop = () => invoke<void>("stop");
export const pause = () => invoke<void>("pause");
export const resume = () => invoke<void>("resume");
export const respond = (response: Response) =>
  invoke<void>("respond", { response });

export const getSettings = () => invoke<Settings>("get_settings");

/** Rejects with the list of validation or save errors. */
export const saveSettings = (settings: Settings) =>
  invoke<void>("save_settings", { settings });

/** Calls `handler` with each status the backend emits. */
export function onStatus(handler: (status: Status) => void): Promise<UnlistenFn> {
  return listen<Status>("status", (event) => handler(event.payload));
}
