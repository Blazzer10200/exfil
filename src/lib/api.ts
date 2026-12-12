// Typed wrappers over the Tauri backend commands. Mirrors the Rust signatures
// in src-tauri/src/commands.rs (plus hotkeys, tray, updater) — keep in sync.

import { invoke } from "@tauri-apps/api/core";

export interface ColorDials {
  gamma: number; // 0.30..2.80, 1.0 neutral
  brightness: number; // -0.50..0.50, 0 neutral
  contrast: number; // 0.50..2.00, 1.0 neutral
}

export interface Preset {
  slot: string;
  name: string;
  dials: ColorDials;
  vibrance: number; // level in the machine's driver-reported scale (see VibranceInfo)
  exe?: string | null; // bound program (lowercased exe basename) or null
}

export interface PresetStore {
  presets: Preset[];
  active: string;
  next_id: number;
  autostart: boolean;
  hotkeys: boolean;
  dither: boolean;
  /** Monitor ids presets colour; empty = every monitor. */
  monitors: string[];
}

export interface VibranceInfo {
  current: number;
  min: number;
  max: number;
  default: number;
}

export interface SystemStatus {
  /** GPU vendor providing vibrance, or null when only gamma is available. */
  vendor: "nvidia" | "amd" | null;
  vibrance: VibranceInfo | null;
  /** The GPU driver's dithering can be switched from EXFIL (NVIDIA only). */
  dither_supported: boolean;
  /** Bits per channel the outputs carry (8 when the driver can't say). */
  output_bits: number;
}

export const getStatus = () => invoke<SystemStatus>("get_status");
export const getPresets = () => invoke<PresetStore>("get_presets");

export const applyColor = (dials: ColorDials, vibrance: number) =>
  invoke<void>("apply_color", { dials, vibrance });

export const selectPreset = (slot: string) =>
  invoke<Preset>("select_preset", { slot });

export const savePreset = (slot: string, dials: ColorDials, vibrance: number) =>
  invoke<void>("save_preset", { slot, dials, vibrance });

export const resetDisplay = () => invoke<void>("reset_display");

// How many of the 256 shades these dials keep on a signal carrying `bits` per
// channel (256 = none lost). Pure math on the backend, nothing is applied.
export const countShades = (dials: ColorDials, bits: number) =>
  invoke<number>("count_shades", { dials, bits });

// Driver dithering (NVIDIA): smooths the banding a preset causes on an 8-bit
// signal. Applied live and persisted; setDither returns the new value.
export const setDither = (enabled: boolean) =>
  invoke<boolean>("set_dither", { enabled });

// Preset CRUD. create returns the new preset; delete returns the fresh store.
export const createPreset = (name: string) =>
  invoke<Preset>("create_preset", { name });

export const deletePreset = (slot: string) =>
  invoke<PresetStore>("delete_preset", { slot });

export const renamePreset = (slot: string, name: string) =>
  invoke<void>("rename_preset", { slot, name });

// Program binding. setBinding returns the fresh store (binding badges re-sync);
// pass exe = null to clear. listWindowPrograms → visible-window programs for the picker.
export const setBinding = (slot: string, exe: string | null) =>
  invoke<PresetStore>("set_binding", { slot, exe });

// Programs with a visible window, as {exe, title} — the binder's picker source.
// `exe` is the basename the watcher binds on; `title` is shown to the user.
export type WindowProc = { exe: string; title: string };
export const listWindowPrograms = () =>
  invoke<WindowProc[]>("list_window_programs");

// Import/export. The frontend picks the path via the dialog plugin; the backend
// does the file I/O. export writes user presets (not Normal) to `path`; import
// appends presets from `path` and returns the fresh store.
export const exportPresets = (path: string) =>
  invoke<void>("export_presets", { path });

export const importPresets = (path: string) =>
  invoke<PresetStore>("import_presets", { path });

// Start-with-Windows preference (HKCU Run key + persisted flag).
// setAutostart returns the new value.
export const getAutostart = () => invoke<boolean>("get_autostart");
export const setAutostart = (enabled: boolean) =>
  invoke<boolean>("set_autostart", { enabled });

// Global hotkeys preference (Ctrl+Shift+F9 cycles presets, Ctrl+Shift+F10
// snaps to Normal — handled backend-side, no window focus needed).
// setHotkeys returns the new value.
export const setHotkeys = (enabled: boolean) =>
  invoke<boolean>("set_hotkeys", { enabled });

// Settings-page system actions. uninstallApp launches the NSIS uninstaller and
// exits the app (errors if this copy wasn't installed via the setup wizard);
// openUrl opens an https link in the default browser.
export const uninstallApp = () => invoke<void>("uninstall_app");
export const openUrl = (url: string) => invoke<void>("open_url", { url });

// Auto-update (GitHub Releases, signature-verified). checkUpdate resolves to
// metadata for a newer build or null when up to date. installUpdate downloads +
// installs, emitting "update-progress" (0..=100); on success the app restarts,
// so the promise only settles on failure. The backend also checks on boot and
// emits "update-available" with the same metadata shape.
export type UpdateMeta = { version: string; notes: string };
export const checkUpdate = () => invoke<UpdateMeta | null>("check_update");
export const installUpdate = () => invoke<void>("install_update");

// Foreground program (lowercased exe basename) or null for desktop / shell /
// EXFIL itself. The backend also emits "in-front" with the same payload
// whenever it changes.
export const getInFront = () => invoke<string | null>("get_in_front");

// Primary monitor as the previews label it ("DISPLAY1", physical size).
export type MonitorInfo = { name: string; width: number; height: number };
export const primaryMonitor = () => invoke<MonitorInfo | null>("primary_monitor");

// Connected monitors, left to right, and which ones presets colour. A monitor
// in Windows HDR gets vibrance but keeps a neutral gamma ramp.
export type MonitorRow = {
  id: string; // stable monitor device path
  name: string; // EDID name, e.g. "Q27GAZD"
  gdi: string; // "\\.\DISPLAY1"
  primary: boolean;
  hdr: boolean;
  hdr_capable: boolean;
  x: number;
  colored: boolean;
};
export const listMonitors = () => invoke<MonitorRow[]>("list_monitors");
// ids = monitors to colour; [] = every monitor. Re-applies the active preset.
export const setMonitors = (ids: string[]) =>
  invoke<MonitorRow[]>("set_monitors", { ids });

// Windows HDR for one monitor only (Win+Alt+B flips all of them). Returns the
// fresh monitor list.
export const setHdr = (id: string, on: boolean) =>
  invoke<MonitorRow[]>("set_hdr", { id, on });

// One monitor's white balance on the GPU: [red, green, blue] multipliers,
// 0.5..1.0 (1.0 = unchanged). Changes that monitor only.
export const getWhiteBalance = (id: string) => invoke<[number, number, number]>("get_white_balance", { id });
export const setWhiteBalance = (id: string, r: number, g: number, b: number) =>
  invoke<void>("set_white_balance", { id, r, g, b });

// The monitor's own picture settings over DDC/CI (what its on-screen menu
// changes). Only the controls the monitor answers for are returned.
export type MonitorControlName = "brightness" | "contrast" | "red" | "green" | "blue";
export type MonitorControl = { name: MonitorControlName; value: number; max: number };
export const getMonitorControls = (gdi: string) =>
  invoke<MonitorControl[]>("get_monitor_controls", { gdi });
// Returns the value the monitor reports afterwards.
export const setMonitorControl = (gdi: string, control: MonitorControlName, value: number) =>
  invoke<number>("set_monitor_control", { gdi, control, value });

// Accent palette cycled by a preset's position among non-Normal presets.
// Normal is fixed grey; everything else pulls from a 6-hue set (see app.css).
const ACCENT_CYCLE = [
  "var(--slot-a)",
  "var(--slot-b)",
  "var(--slot-c)",
  "var(--slot-d)",
  "var(--slot-e)",
  "var(--slot-f)",
];

export const slotAccent = (slot: string, index = 0): string => {
  if (slot === "Normal") return "var(--slot-normal)";
  return ACCENT_CYCLE[index % ACCENT_CYCLE.length];
};
