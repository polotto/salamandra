<p align="center">
  <img src="assets/logo/salamandra.svg" alt="Salamandra logo" width="128" height="128">
</p>

<h1 align="center">Salamandra</h1>

<p align="center">
  <a href="https://github.com/polotto/salamandra/actions/workflows/ci.yml"><img src="https://github.com/polotto/salamandra/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <br>
  <b>English</b> | <a href="README.pt-BR.md">Português</a>
</p>

Open source configurator for gaming mice on Windows, Linux and macOS.

It sets lighting, DPI, polling rate, profiles, buttons and macros straight in
the mouse memory, without the vendor software, which only exists for Windows.

## Status

Test version (pre-release). Download the installer for your system from
[Releases](https://github.com/polotto/salamandra/releases) and see
[How to install](#how-to-install).

## Screenshots

The app, the command line and the MCP server.

<table>
<tr><td width="50%"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/app-dpi-dark-en.png"><img src="docs/screenshots/app-dpi-light-en.png" alt="DPI levels" width="100%"></picture></td><td width="50%"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/app-lighting-dark-en.png"><img src="docs/screenshots/app-lighting-light-en.png" alt="Lighting" width="100%"></picture></td></tr>
<tr><td width="50%"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/app-buttons-dark-en.png"><img src="docs/screenshots/app-buttons-light-en.png" alt="Buttons" width="100%"></picture></td><td width="50%"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/app-macros-dark-en.png"><img src="docs/screenshots/app-macros-light-en.png" alt="Macros" width="100%"></picture></td></tr>
</table>

The app screenshots use example data on a simulated mouse. They follow your light or dark theme.

<p align="center"><img src="docs/screenshots/cli-show.png" alt="Output of salamandra show on a terminal" width="70%"></p>

The command line, on a real M901-1 (`salamandra show 1`). Its messages are in Portuguese for now.

<p align="center"><img src="docs/screenshots/mcp-tools.png" alt="List of MCP server tools" width="70%"></p>

The tools of the MCP server (`salamandra-mcp`), which any MCP client can call.

## Compatibility

### Mice

| Mouse | USB | Status |
| --- | --- | --- |
| Redragon M901-1 Perdition 2 | `04d9:fc40` | supported and tested |
| Redragon M908 Impact | `04d9:fc4d` | untested: mapped from the official software and public docs ([details](docs/models/m908-impact.md)) |
| Redragon M719 Invader | `04d9:fc4f` | untested: mapped from the official software and public docs ([details](docs/models/m719-invader.md)) |
| Redragon M711 Cobra | `04d9:fc30` | untested: mapped from the official software and public docs ([details](docs/models/m711-cobra.md)) |

**Untested** means the model was never checked on the physical mouse. The app
shows a banner and the command line prints a warning before every write. It
writes anyway, so back up first (`salamandra backup`) and report what happened
with the "Mouse support" issue form. Other models are not recognized yet: each
one must be mapped first, because writing to the wrong address can leave the
mouse behaving unexpectedly. Have another mouse and want
to help? Open an issue asking for support for that model (see
[CONTRIBUTING.md](CONTRIBUTING.md)).

To find the USB ID of your mouse: on Linux, `lsusb`; on macOS, System
Information > USB; on Windows, Device Manager > mouse properties > Details >
Hardware Ids.

### Systems

| System | Configure the mouse | Shortcuts run on the PC | Tested with the mouse |
| --- | --- | --- | --- |
| macOS 13 or newer | yes | yes (asks for Accessibility permission) | yes (Apple Silicon) |
| Windows 10 and 11 | yes | yes | not yet |
| Linux | yes (needs the udev rule) | X11 only; Wayland not yet | not yet |

"Not yet" means it builds and passes the automated tests, but nobody has tested
it with the mouse on that system. If you did, tell us in an issue.

### Vendor software features

| Feature | Status |
| --- | --- |
| 5 profiles and active profile switch | done |
| Polling rate (125, 250, 500, 1000 Hz) and scroll speed | done |
| DPI: 5 levels from 100 to 24000, separate X and Y, active level | done |
| Lighting: static, breathing, blinking, off, color, brightness and speed (M908 Impact also has rainbow, wave, alternating and reactive, untested) | done |
| Buttons: clicks, key, key combo, media, macro, rapid fire, DPI, profile, polling, scroll, LED mode, disable | done |
| Shortcuts (copy, paste, browser, lock...), run by the PC | done |
| Macros: 15, up to 63 actions, keyboard recording with real timing, editing | done |
| Save and load profile to a file, backup, restore, factory reset | done |
| Tray icon and on screen notices from the mouse (profile, DPI, polling) | done |
| Start with the system, hidden in the tray (About tab) | done |
| Pointer speed, acceleration and double click (system settings) | to do |

The full list, with where each feature lives in the mouse, is in
[docs/official-features.md](docs/official-features.md).

## How to install

From the [Releases](https://github.com/polotto/salamandra/releases) page,
download:

| System | File |
| --- | --- |
| Windows | `salamandra-vx.y.z-windows-x86_64.zip` |
| macOS (Intel and Apple Silicon) | `salamandra-vx.y.z-macos-universal.dmg` |
| Linux (Debian, Ubuntu) | `salamandra_x.y.z_amd64.deb` |

The installers are not signed, so the system warns you the first time:

- **Windows**: on the SmartScreen warning, click "More info" and "Run anyway".
- **macOS**: drag the app to Applications. The first time, open System
  Settings > Privacy & Security and click "Open Anyway". If macOS says the app
  is damaged, run
  `xattr -dr com.apple.quarantine /Applications/Salamandra.app`.
  The app is signed with a fixed identifier, so the Accessibility permission
  survives new builds. After updating from a build older than this fix, remove
  Salamandra from Privacy & Security > Accessibility with the − button and add it
  once more. The same applies once to the move from `com.polotto.salamandra` to
  `dev.polotto.salamandra`; your saved settings are carried over by the app.
- **Linux**: the `.deb` already installs the udev rule.

### Command line and MCP server

Each release also has the command line (`salamandra`) and the MCP server
(`salamandra-mcp`) in one archive per system, with no installer and no extra
dependency:

| System | File |
| --- | --- |
| Windows | `salamandra-cli-vx.y.z-windows-x86_64.zip` |
| macOS (Intel and Apple Silicon) | `salamandra-cli-vx.y.z-macos-universal.tar.gz` |
| Linux | `salamandra-cli-vx.y.z-linux-x86_64.tar.gz` |

Extract it and put the two files in a folder on your `PATH`:

```sh
# macOS and Linux
mkdir salamandra-cli && tar -xzf salamandra-cli-vx.y.z-<system>.tar.gz -C salamandra-cli
cd salamandra-cli
sudo install salamandra salamandra-mcp /usr/local/bin/
salamandra devices   # lists the connected devices and what each can do
salamandra show
```

On Windows, extract the zip, move `salamandra.exe` and `salamandra-mcp.exe` to
a folder of your choice and add it to the `Path` variable.

- **macOS**: if the system blocks the binaries, run
  `xattr -d com.apple.quarantine salamandra salamandra-mcp` before installing.
- **Linux**: install the udev rule (see "Linux: mouse access without root"),
  or the commands will need root.

Everything is in `salamandra --help`. The MCP server is registered in
[MCP server](#mcp-server).

### Keyboard (macOS)

The **Keyboard** tab turns Caps Lock, Right Command or Right Option into a Hyper
key and binds shortcuts to opening apps, keys, media, volume and scrolling.
Allow Salamandra in System Settings > Privacy & Security > Accessibility and
reopen the app. Quit other keyboard remappers. No keystroke is stored. Letters follow the active keyboard layout. Window actions focus, swap, resize, maximize and move windows between screens.

## How to build

You need stable [Rust](https://rustup.rs) and [Node.js](https://nodejs.org) 22
or newer. On Linux, also the WebKitGTK and hidapi libraries:

```sh
sudo apt-get install libudev-dev libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libxdo-dev
```

App:

```sh
./run.sh dev                       # to try it
./run.sh build                     # release binary (on macOS, the .app)
./run.sh install                   # macOS: build and install into ~/Applications
```

Command line and MCP server, with no window, Node.js, WebKit or libxdo (on
Linux only `libudev-dev`), built from the repo:

```sh
./run.sh cli                       # target/release/salamandra and salamandra-mcp
target/release/salamandra --help
target/release/salamandra show
```

### MCP server

`salamandra-mcp` lets an agent read and set the mouse. It speaks the Model
Context Protocol over stdio, one JSON message per line. Register it in Claude
Code with:

```sh
claude mcp add salamandra -- /full/path/to/salamandra-mcp
```

Other MCP clients take the same server in their JSON configuration:

```json
{ "mcpServers": { "salamandra": { "command": "/full/path/to/salamandra-mcp" } } }
```

With more than one supported mouse plugged in, choose one with the
`SALAMANDRA_MODEL` environment variable (a model id, for example `m908-impact`).

Tools: `mouse_show`, `mouse_macro_get`, `mouse_backup`, `mouse_set_profile`,
`mouse_set_led`, `mouse_set_dpi`, `mouse_set_active_dpi_level`,
`mouse_set_polling_rate`, `mouse_set_scroll`, `mouse_set_button`,
`mouse_set_macro`, `mouse_reset` and `mouse_restore`. Everything except the two
reads writes to the mouse memory; `mouse_reset` and `mouse_restore` replace the
whole configuration and are marked as destructive, so clients ask before
running them. The server uses the same checks as the CLI, so it also refuses to
leave a profile without a left click. Make a `mouse_backup` first.

### Linux: mouse access without root

Only for the CLI archive or a local build (the `.deb` already does this). From a clone, copy the file; otherwise download it:

```sh
# from a clone:
sudo cp packaging/linux/70-salamandra.rules /etc/udev/rules.d/
# or without a clone:
sudo curl -fsSL https://raw.githubusercontent.com/polotto/salamandra/main/packaging/linux/70-salamandra.rules \
  -o /etc/udev/rules.d/70-salamandra.rules
sudo udevadm control --reload-rules && sudo udevadm trigger
```

Then unplug the mouse and plug it back in.

### macOS: shortcuts

For the shortcuts (copy, paste, browser) to work, give Salamandra permission in
System Settings > Privacy & Security > Accessibility. Configuring the mouse
needs no permission.

## Before you change anything: back up

From the About screen of the app, or from the command line:

```sh
cargo run -p salamandra-cli -- backup my-mouse.json
cargo run -p salamandra-cli -- restore my-mouse.json
```

## Why "Salamandra"

In European legends, the salamander is the creature that lives in fire. Pliny
the Elder wrote that it walked through flames without burning, and Paracelsus
made it the elemental spirit of fire. A fire being, red as embers, from the
same family of legends as dragons, but small and with no owner.

The name recalls the world of red dragons without using anyone's brand.

## Contributing

Fixes, tests on other systems and support for new mice are welcome. Read
[CONTRIBUTING.md](CONTRIBUTING.md) first.

## Disclaimer

Independent project, not affiliated with Redragon or any manufacturer. Brand
and product names belong to their owners and appear only to say which mice the
project is compatible with.

The configuration protocol was documented by reverse engineering, for
interoperability. This repository has no code, binaries, images or text from
the vendor software.

Use at your own risk: writing a wrong configuration can leave the mouse
behaving unexpectedly. Back up before making changes.

## License

MIT. See [LICENSE](LICENSE).
