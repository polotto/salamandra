// Espelho dos modelos de `salamandra-driver-redragon` (serde: enums como {type, value}).

export type PollingRate = "Hz125" | "Hz250" | "Hz500" | "Hz1000";

export interface DpiLevel {
  enabled: boolean;
  x: number;
  y: number;
}

export type LedMode =
  | { type: "Off" }
  | { type: "Steady" }
  | { type: "Breathing"; value: { speed: number } }
  | { type: "Flash"; value: { speed: number } }
  | { type: "Cycle" }
  | { type: "Rainbow"; value: { speed: number } }
  | { type: "Wave"; value: { speed: number } }
  | { type: "Alternating"; value: { speed: number } }
  | { type: "Reactive"; value: { speed: number } };

export interface Led {
  rgb: [number, number, number];
  mode: LedMode;
  brightness: number;
}

export type FireTarget =
  | { type: "Left" }
  | { type: "Right" }
  | { type: "Middle" }
  | { type: "Key"; value: number };

export type Special =
  | "DpiCycle"
  | "DpiUp"
  | "DpiDown"
  | "ScrollUp"
  | "ScrollDown"
  | "ProfileSwitch"
  | "RateUp"
  | "RateDown"
  | "LedModeSwitch";

export type Shortcut =
  | "Cut" | "Copy" | "Paste" | "SelectAll" | "Find" | "New" | "Print" | "Save"
  | "SwitchWindow" | "CloseWindow" | "OpenFileManager" | "Run" | "ShowDesktop" | "Lock"
  | "BrowserHome" | "BrowserBack" | "BrowserForward" | "BrowserStop" | "BrowserRefresh"
  | "BrowserSearch" | "BrowserFavorites" | "Mail";

export type ButtonAction =
  | { type: "Disabled" }
  | { type: "LeftClick" }
  | { type: "RightClick" }
  | { type: "MiddleClick" }
  | { type: "Back" }
  | { type: "Forward" }
  | { type: "Key"; value: number }
  | { type: "Combo"; value: { modifiers: number; key: number } }
  | { type: "Media"; value: number }
  | { type: "Fire"; value: { target: FireTarget; times: number; delay_ms: number } }
  | { type: "Macro"; value: { index: number; repeat_while_held: boolean; count: number } }
  | { type: "Special"; value: Special }
  | { type: "Shortcut"; value: Shortcut }
  | { type: "Raw"; value: [number, number, number, number] };

export interface Profile {
  polling_rate: PollingRate | null;
  scroll_speed: number;
  active_dpi_level: number;
  dpi_levels: DpiLevel[];
  led: Led;
  buttons: ButtonAction[];
}

export type MouseButton = "Left" | "Right" | "Middle";

export type MacroEvent =
  | { type: "KeyDown"; value: number }
  | { type: "KeyUp"; value: number }
  | { type: "MouseDown"; value: MouseButton }
  | { type: "MouseUp"; value: MouseButton }
  | { type: "Delay"; value: number };

export interface ModelInfo {
  id: string;
  name: string;
  vendor_id: number;
  product_id: number;
  /** Versão do dispositivo (bcdDevice), se o sistema informa. */
  release: number | null;
  tested: boolean;
  source: string;
  /** Índices de botão (0 a 19) que o mouse tem. */
  buttons: number[];
  /** Todos os DPI que o sensor aceita, em ordem. */
  dpi_values: number[];
  /** Quantas macros o mouse tem. */
  macro_slots: number;
  led_modes: LedMode["type"][];
}

export interface Snapshot {
  model: ModelInfo;
  active_profile: number;
  profiles: Profile[];
  macros: MacroEvent[][];
}

export type DeviceEvent =
  | { type: "ProfileChanged"; value: number }
  | { type: "DpiLevelChanged"; value: number }
  | { type: "PollingRateChanged"; value: PollingRate | null }
  | { type: "LedModeChanged"; value: [number, number, number] }
  | { type: "ShortcutPressed"; value: Shortcut }
  | { type: "ShortcutReleased" };

/** Mouse conectado que o app sabe configurar. */
export interface ConnectedMouse {
  id: string;
  name: string;
}

export type Modifier = "Ctrl" | "Shift" | "Alt" | "Cmd";
export type Builtin =
  | "MissionControl"
  | "Launchpad"
  | "ShowDesktop"
  | "PlayPause"
  | "NextTrack"
  | "PreviousTrack"
  | "VolumeUp"
  | "VolumeDown"
  | "Mute"
  | "ScrollUp"
  | "ScrollDown"
  | "WindowFocusLeft"
  | "WindowFocusRight"
  | "WindowFocusUp"
  | "WindowFocusDown"
  | "WindowMoveLeft"
  | "WindowMoveRight"
  | "WindowMoveUp"
  | "WindowMoveDown"
  | "WindowWider"
  | "WindowNarrower"
  | "WindowTaller"
  | "WindowShorter"
  | "WindowMaximize"
  | "WindowFullscreen"
  | "WindowCenter"
  | "WindowNextScreen"
  | "WindowPrevScreen";

export type CustomAction =
  | { type: "Keys"; modifiers: Modifier[]; key: string }
  | { type: "Builtin"; name: Builtin }
  | { type: "Hyper" }
  | { type: "OpenApp"; name: string }
  | { type: "OpenUrl"; url: string }
  | { type: "Command"; argv: string[] }
  | { type: "Wait"; ms: number }
  | { type: "Sequence"; steps: CustomAction[] };

export interface CustomActions {
  format: string;
  version: number;
  bindings: Partial<Record<Shortcut, CustomAction>>;
}

export type HyperSource = "CapsLock" | "RightCommand" | "RightOption";

/** Dispositivo que manda teclas: o par USB fornecedor e produto. */
export interface KeySource {
  vendor: number;
  product: number;
  name: string;
}

export interface KeyBinding {
  /** Sem valor, vale a tecla de qualquer dispositivo. */
  device?: { vendor: number; product: number } | null;
  hyper: boolean;
  modifiers: Modifier[];
  key: string;
  action: CustomAction;
}

export interface KeyboardConfig {
  format: string;
  version: number;
  hyper: { enabled: boolean; source: HyperSource; modifiers: Modifier[] };
  bindings: KeyBinding[];
}

export interface LightPattern {
  id: number;
  name_en: string;
  name_pt: string;
  has_speed: boolean;
  has_brightness: boolean;
  has_color: boolean;
  has_random_color: boolean;
  settings: { speed: number; brightness: number; color: number } | null;
}

export interface LightColor {
  id: number;
  name_en: string;
  name_pt: string;
  random: boolean;
}

export interface KeyInfo {
  index: number;
  name: string;
  editable: boolean;
}

export interface KeyChoice {
  usage: number;
  name: string;
  media: boolean;
}

export interface MacroStep {
  key: number;
  down: boolean;
  delay_ms: number;
}

export interface MacroSlot {
  slot: number;
  repeat: number;
  steps: MacroStep[];
  supported: boolean;
  names: string[];
}

export interface KeysState {
  keys: KeyInfo[];
  choices: KeyChoice[];
}

export interface LightState {
  active: number;
  patterns: LightPattern[];
  colors: LightColor[];
  speed_min: number;
  speed_max: number;
  brightness_min: number;
  brightness_max: number;
}

/** Cores por tecla dos modos de jogo: `groups[modo][led]` em `rrggbb`. */
export interface GameLightState {
  groups: string[][];
}

/** Desenho físico de um dispositivo (vem do driver; ver `layout.rs`). */
export interface KeyBox {
  matrix: number;
  led: number;
  x: number;
  y: number;
  w: number;
  h: number;
  /** Camada da tecla (ex.: `"fn"`); sem valor é a camada principal. */
  layer?: string;
  /** Texto fixo da tecla (ex.: `Fn+F1`). */
  label?: string;
  /** Função de fábrica (nome como a leitura do teclado, ex.: `esc`, `media:next`). */
  default?: string;
}
export interface DeviceLayout {
  id: string;
  name: string;
  width: number;
  height: number;
  groups: number;
  leds: number;
  keys: KeyBox[];
}
