import { invoke, listen, type Unlisten } from "./bridge";
import type { DeviceLayout, GameLightState, KeysState, MacroSlot, MacroStep, LightState, ConnectedMouse, CustomActions, DeviceEvent, KeyboardConfig, KeySource, MacroEvent, Profile, Snapshot } from "./types";

export const connect = (model?: string) => invoke<Snapshot>("connect", { model });
export const connectedMice = () => invoke<ConnectedMouse[]>("connected_mice");
export const saveProfile = (index: number, profile: Profile) =>
  invoke<Profile>("save_profile", { index, profile });
export const setActiveProfile = (index: number) => invoke<number>("set_active_profile", { index });
export const setMacro = (index: number, events: MacroEvent[]) =>
  invoke<MacroEvent[]>("set_macro", { index, events });
export const keyNames = () => invoke<[string, number][]>("key_names");
export const macroNames = () => invoke<string[]>("macro_names");
export const setMacroNames = (names: string[]) => invoke<void>("set_macro_names", { names });
export const customActions = () => invoke<{ actions: CustomActions; load_error: string | null }>("custom_actions");
export const setCustomActions = (actions: CustomActions) => invoke<void>("set_custom_actions", { actions });
export const exportProfile = (path: string, profile: Profile) => invoke<void>("export_profile", { path, profile });
export const importProfile = (path: string) => invoke<Profile>("import_profile", { path });
export const resetAll = () => invoke<Snapshot>("reset_all");
export const factoryDefaults = (index: number) => invoke<Profile>("factory_defaults", { index });
export const backup = (path: string) => invoke<void>("backup", { path });
export const restore = (path: string) => invoke<Snapshot>("restore", { path });

export const onDeviceEvent = (f: (e: DeviceEvent) => void): Promise<Unlisten> =>
  listen<DeviceEvent>("device-event", f);
export const onServiceError = (f: (msg: string) => void): Promise<Unlisten> =>
  listen<string>("service-error", f);
export const setTrayText = (open: string, quit: string) => invoke<void>("set_tray_text", { open, quit });
export const keyboardConfig = () => invoke<{ config: KeyboardConfig; load_error: string | null }>("keyboard_config");
export const setKeyboardConfig = (config: KeyboardConfig) => invoke<void>("set_keyboard_config", { config });
export const keySources = () => invoke<KeySource[]>("key_sources");
export const installedApps = () => invoke<string[]>("installed_apps");
export const appVersion = () => invoke<string>("app_version");
export type PermissionItem = { id: string; status: "granted" | "missing" | "manual"; can_open: boolean };
export const permissions = () => invoke<PermissionItem[]>("permissions");
export const openPermissionSettings = (id: string) => invoke<null>("open_permission_settings", { id });
export const autostartEnabled = () => invoke<boolean>("autostart_enabled");
export const setAutostart = (enabled: boolean) => invoke<null>("set_autostart", { enabled });
export const onKeyboardError = (fn: (message: string) => void) => listen<string>("keyboard-error", fn);
export const keyboardLight = () => invoke<LightState>("keyboard_light");
export const setKeyboardLight = (pattern: number, speed: number | null, brightness: number | null, color: number | null) =>
  invoke<LightState>("set_keyboard_light", { pattern, speed, brightness, color });
export const keyboardConnected = () => invoke<boolean>("keyboard_connected");
export const keyboardMacros = () => invoke<MacroSlot[]>("keyboard_macros");
export const setKeyboardMacro = (slot: number, repeat: number, steps: MacroStep[]) =>
  invoke<MacroSlot[]>("set_keyboard_macro", { slot, repeat, steps });
export const assignKeyboardMacro = (index: number, slot: number, mode: string) =>
  invoke<KeysState>("assign_keyboard_macro", { index, slot, mode });
export const keyboardModel = () => invoke<string | null>("keyboard_model");
export const deviceLayout = (id: string) => invoke<DeviceLayout>("device_layout", { id });
export const keyboardGameLight = () => invoke<GameLightState>("keyboard_game_light");
export const setKeyboardGameKey = (group: number, led: number, color: string) =>
  invoke<GameLightState>("set_keyboard_game_key", { group, led, color });
export const fillKeyboardGameGroup = (group: number, color: string) =>
  invoke<GameLightState>("fill_keyboard_game_group", { group, color });
export const keyboardKeys = () => invoke<KeysState>("keyboard_keys");
export const setKeyboardKey = (index: number, usage: number, media: boolean) =>
  invoke<KeysState>("set_keyboard_key", { index, usage, media });
