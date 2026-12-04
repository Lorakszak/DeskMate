// Typed wrappers around Tauri invoke() and event listeners, so components never call IPC directly.
import { getVersion } from "@tauri-apps/api/app";
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { openUrl } from "@tauri-apps/plugin-opener";
import type { Posture, Preset, Response, Settings, Status } from "./types";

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

/**
 * Rejects with the list of validation or save errors, or with a single string if
 * the settings could not be read at all (e.g. a number that is not a whole number).
 */
export const saveSettings = (settings: Settings) =>
  invoke<void>("save_settings", { settings });

/** The settings a preset stands for. Nothing is applied or saved. */
export const getPreset = (preset: Preset) =>
  invoke<Settings>("get_preset", { preset });

/** Full path of the settings file. */
export const getSettingsPath = () => invoke<string>("get_settings_path");

/** Calls `handler` with each status the backend emits. */
export function onStatus(handler: (status: Status) => void): Promise<UnlistenFn> {
  return listen<Status>("status", (event) => handler(event.payload));
}

/** App version from the Tauri config. */
export const appVersion = () => getVersion();

/** Label of the window this page runs in, e.g. "main" or "overlay-0". */
export const windowLabel = () => getCurrentWindow().label;

/** The project page. The main window's capability allows opening only this URL. */
export const PROJECT_URL = "https://github.com/Lorakszak/DeskMate";

/** Opens the project page in the default browser. */
export const openProjectPage = () => openUrl(PROJECT_URL);
