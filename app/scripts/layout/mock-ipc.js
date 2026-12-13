// Simula o backend Rust para capturas de layout. Injetado antes da página.
// `window.__MOCK = { empty: true }` (definido antes) simula nenhum dispositivo.
(() => {
  const cfg = window.__MOCK || {};
  const empty = !!cfg.empty;
  const clone = (v) => JSON.parse(JSON.stringify(v));

  const colors = [[255, 0, 0], [0, 255, 0], [0, 128, 255], [255, 160, 0], [180, 0, 255]];
  const modes = [
    { type: "Steady" }, { type: "Breathing", value: { speed: 2 } }, { type: "Cycle" },
    { type: "Rainbow", value: { speed: 3 } }, { type: "Off" },
  ];
  const click = (type) => ({ type });
  const buttons = () => {
    const b = [click("LeftClick"), click("RightClick"), click("MiddleClick"), click("Back"), click("Forward"),
      { type: "Special", value: "DpiUp" }, { type: "Special", value: "DpiDown" }, { type: "Special", value: "DpiCycle" },
      { type: "Combo", value: { modifiers: 1, key: 6 } }, { type: "Key", value: 4 },
      { type: "Media", value: 205 }, { type: "Shortcut", value: "Copy" }, { type: "Shortcut", value: "Paste" },
      { type: "Fire", value: { target: { type: "Left" }, times: 3, delay_ms: 40 } },
      { type: "Macro", value: { index: 0, repeat_while_held: true, count: 1 } },
      { type: "Special", value: "ProfileSwitch" }, { type: "Special", value: "ScrollUp" },
      { type: "Special", value: "ScrollDown" }, { type: "Shortcut", value: "BrowserBack" }, { type: "Disabled" }];
    return b;
  };
  const profile = (i) => ({
    polling_rate: ["Hz1000", "Hz500", "Hz250", "Hz125", "Hz1000"][i],
    scroll_speed: 3 + i,
    active_dpi_level: i % 5,
    dpi_levels: [800, 1200, 1600, 3200, 6400].map((v, k) => ({ enabled: k < 4 || i === 0, x: v, y: v })),
    led: { rgb: colors[i], mode: modes[i], brightness: 3 },
    buttons: buttons(),
  });
  const dpi_values = Array.from({ length: 128 }, (_, i) => 100 + i * 100);
  const model = {
    id: "m901-1", name: "Redragon M901-1 Perdition 2", vendor_id: 0x04d9, product_id: 0xfc40,
    release: 0x0100, tested: true, source: "software oficial", buttons: Array.from({ length: 20 }, (_, i) => i),
    dpi_values, macro_slots: 15,
    led_modes: ["Off", "Steady", "Breathing", "Cycle", "Rainbow"],
  };
  const macros = Array.from({ length: 15 }, (_, i) =>
    i === 0
      ? [{ type: "KeyDown", value: 4 }, { type: "Delay", value: 30 }, { type: "KeyUp", value: 4 },
         { type: "MouseDown", value: "Left" }, { type: "Delay", value: 50 }, { type: "MouseUp", value: "Left" }]
      : i === 1 ? [{ type: "KeyDown", value: 5 }, { type: "KeyUp", value: 5 }] : []);
  const snapshot = () => ({ model, active_profile: 1, profiles: Array.from({ length: 5 }, (_, i) => profile(i)), macros: clone(macros) });

  const keyNames = [["A", 4], ["B", 5], ["C", 6], ["D", 7], ["Enter", 40], ["Esc", 41], ["Space", 44], ["F1", 58], ["Left Ctrl", 224]];
  let macroNames = ["Rajada", "Combo de skill", ...Array(13).fill("")];

  let customActions = {
    format: "salamandra-actions", version: 1,
    bindings: {
      Copy: { type: "Keys", modifiers: ["Cmd"], key: "C" },
      Paste: { type: "Builtin", name: "MissionControl" },
      BrowserHome: { type: "OpenUrl", url: "https://example.com/uma/url/bem/longa/para/testar/overflow" },
      Run: { type: "OpenApp", name: "Visual Studio Code" },
      Lock: { type: "Sequence", steps: [{ type: "Hyper" }, { type: "Wait", ms: 200 }, { type: "Command", argv: ["open", "-a", "Notes"] }] },
    },
  };
  let keyboardConfig = {
    format: "salamandra-keyboard", version: 1,
    hyper: { enabled: true, source: "CapsLock", modifiers: ["Ctrl", "Shift", "Alt", "Cmd"] },
    bindings: [
      { hyper: true, modifiers: [], key: "T", action: { type: "OpenApp", name: "Terminal" } },
      { hyper: true, modifiers: [], key: "B", action: { type: "OpenApp", name: "Google Chrome" } },
      { hyper: false, modifiers: ["Ctrl", "Alt"], key: "Left", action: { type: "Builtin", name: "WindowMoveLeft" } },
      { hyper: true, modifiers: ["Shift"], key: "M", action: { type: "Builtin", name: "PlayPause" } },
    ],
  };

  const pats = [
    ["Static", "Fixa", true, true, true], ["Breathing", "Respiração", true, true, true], ["Wave", "Onda", true, true, false],
    ["Rainbow", "Arco-íris", true, true, false], ["Reactive", "Reativa", true, true, true], ["Ripple", "Ondulação", true, true, true],
    ["Off", "Desligada", false, false, false],
  ].map(([en, pt, s, b, c], id) => ({
    id, name_en: en, name_pt: pt, has_speed: s, has_brightness: b, has_color: c, has_random_color: c,
    settings: { speed: 2, brightness: 3, color: 1 },
  }));
  const lightColors = [["Red", "Vermelho"], ["Green", "Verde"], ["Blue", "Azul"], ["Yellow", "Amarelo"], ["Purple", "Roxo"], ["Random", "Aleatório"]]
    .map(([en, pt], id) => ({ id, name_en: en, name_pt: pt, random: en === "Random" }));
  let light = { active: 1, patterns: pats, colors: lightColors, speed_min: 0, speed_max: 4, brightness_min: 0, brightness_max: 4 };

  const kbKeyNames = {"0": "esc", "1": "`", "2": "tab", "3": "capslock", "4": "lshift", "5": "lctrl", "7": "1", "8": "q", "9": "a", "10": "z", "11": "lgui", "12": "f1", "13": "2", "14": "w", "15": "s", "16": "x", "17": "lalt", "18": "f2", "19": "3", "20": "e", "21": "d", "22": "c", "24": "f3", "25": "4", "26": "r", "27": "f", "28": "v", "30": "f4", "31": "5", "32": "t", "33": "g", "34": "b", "35": "space", "36": "f5", "37": "6", "38": "y", "39": "h", "40": "n", "42": "f6", "43": "7", "44": "u", "45": "j", "46": "m", "48": "f7", "49": "8", "50": "i", "51": "k", "52": ",", "53": "ralt", "54": "f8", "55": "9", "56": "o", "57": "l", "58": ".", "59": "rctrl", "60": "f9", "61": "0", "62": "p", "63": ";", "64": "/", "65": "função 20:000000", "66": "f10", "67": "-", "68": "[", "69": "'", "70": "rshift", "72": "f11", "73": "=", "74": "]", "75": "\\", "76": "iso\\", "77": "left", "78": "f12", "79": "backspace", "80": "\\", "81": "enter", "82": "up", "83": "down", "84": "printscreen", "85": "numlock", "86": "kp7", "87": "kp4", "88": "kp1", "89": "right", "90": "kp-", "91": "kp/", "92": "kp8", "93": "kp5", "94": "kp2", "95": "kp0", "96": "kp+", "97": "kp*", "98": "kp9", "99": "kp6", "100": "kp3", "101": "kp.", "103": "numlock", "104": "kp7", "105": "kp4", "106": "kp1", "107": "kp0", "109": "kp/", "110": "kp8", "111": "kp5", "112": "kp2", "115": "kp*", "116": "kp9", "117": "kp6", "118": "kp3", "119": "kp.", "121": "kp-", "122": "kp+", "123": "uso 0x85", "124": "kpenter", "180": "media:player", "181": "media:vol-", "182": "media:vol+", "183": "media:mute", "184": "media:prev", "185": "media:next", "186": "media:play", "187": "media:stop", "188": "media:mail", "189": "media:home", "190": "media:mycomputer", "191": "media:calc"};
  let keys = {
    keys: Object.entries(kbKeyNames).map(([index, name]) => ({ index: Number(index), name, editable: !name.startsWith("função") })),
    choices: [["A", 4], ["B", 5], ["Caps Lock", 57], ["Left Ctrl", 224], ["Esc", 41], ["F13", 104], ["Volume Up", 128]].map(([name, usage]) => ({ name, usage, media: name === "Volume Up" })),
  };

  const kbMacros = Array.from({ length: 32 }, (_, i) => ({
    slot: i + 1, repeat: 1, supported: i !== 2, names: i === 0 ? ["a", "a", "b", "b"] : [],
    steps: i === 0 ? [{ key: 4, down: true, delay_ms: 10 }, { key: 4, down: false, delay_ms: 10 }, { key: 5, down: true, delay_ms: 150 }, { key: 5, down: false, delay_ms: 10 }] : [],
  }));

  const gameLight = { groups: Array.from({ length: 5 }, (_, g) => Array.from({ length: 126 }, (_, i) => (g === 0 && i % 7 === 0 ? "ff0000" : "000000"))) };

  const handlers = {
    connect: () => (empty ? Promise.reject("Mouse não encontrado") : snapshot()),
    connected_mice: () => (empty ? [] : [{ id: model.id, name: model.name }]),
    save_profile: (a) => a.profile,
    set_active_profile: (a) => a.index,
    set_macro: (a) => a.events,
    key_names: () => keyNames,
    macro_names: () => macroNames,
    set_macro_names: (a) => { macroNames = a.names; return null; },
    custom_actions: () => ({ actions: clone(customActions), load_error: null }),
    set_custom_actions: (a) => { customActions = a.actions; return null; },
    export_profile: () => null,
    import_profile: () => profile(0),
    reset_all: () => snapshot(),
    factory_defaults: (a) => profile(a.index),
    backup: () => null,
    restore: () => snapshot(),
    set_tray_text: () => null,
    keyboard_config: () => ({ config: clone(keyboardConfig), load_error: null }),
    set_keyboard_config: (a) => { keyboardConfig = a.config; return null; },
    key_sources: () => [{ vendor: 1240, product: 64576, name: "Perdition 2" }, { vendor: 9610, product: 73, name: "K500-B94" }],
    installed_apps: () => ["Google Chrome", "Terminal", "Visual Studio Code", "Notes", "Spotify", "Safari"],
    app_version: () => "0.4.1",
    permissions: () => [
      { id: "accessibility", status: "missing", can_open: true },
      { id: "input_monitoring", status: "missing", can_open: true },
      { id: "first_open", status: "manual", can_open: true },
    ],
    open_permission_settings: () => null,
    autostart_enabled: () => false,
    set_autostart: () => null,
    keyboard_light: () => clone(light),
    set_keyboard_light: (a) => { light.active = a.pattern; return clone(light); },
    keyboard_connected: () => !empty,
    keyboard_keys: () => clone(keys),
    set_keyboard_key: () => clone(keys),
    keyboard_macros: () => kbMacros.map((m) => clone(m)),
    set_keyboard_macro: (a) => { kbMacros[a.slot - 1] = { slot: a.slot, repeat: a.repeat, steps: a.steps, supported: true, names: [] }; return kbMacros.map((m) => clone(m)); },
    keyboard_model: () => "k500-b94",
    device_layout: (a) => clone(a.id === "m901-1" ? window.__MOUSE_LAYOUT : window.__LAYOUT),
    keyboard_game_light: () => clone(gameLight),
    set_keyboard_game_key: (a) => { gameLight.groups[a.group][a.led] = a.color.replace("#", ""); return clone(gameLight); },
    fill_keyboard_game_group: (a) => { gameLight.groups[a.group] = Array(126).fill(a.color.replace("#", "")); return clone(gameLight); },
    assign_keyboard_macro: () => clone(keys),
    dialog_open: () => null,
    dialog_open_app: () => "/Applications/Safari.app",
    dialog_save: () => null,
    dialog_confirm: () => true,
  };

  window.ipc = {
    postMessage(raw) {
      const { id, cmd, args } = JSON.parse(raw);
      setTimeout(async () => {
        const h = handlers[cmd];
        if (!h) return window.__reply(id, false, "mock: comando sem simulação: " + cmd);
        try { window.__reply(id, true, await h(args || {})); }
        catch (e) { window.__reply(id, false, String(e)); }
      }, 0);
    },
  };
})();
