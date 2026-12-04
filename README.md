# Alarm

Save an HTTP or HTTPS URL and set a custom alarm time in the app. Each day at the
configured time, the app opens the saved URL in the default browser. Closing the
window keeps the app running in the system tray (the menu bar on macOS); use the
tray menu to show it or quit. The alarm also displays a red overlay on each
display. Solve the addition problem on any overlay to dismiss them all; closing an
overlay directly is disabled. The background pulses slowly and remains still when
reduced motion is enabled. Quitting the app or force-quitting it is an emergency
way to dismiss the overlay.

The app registers itself to start at sign-in and starts hidden when launched that
way. Run the installed app once to register it; moving or uninstalling it may
require updating the operating system's startup settings. The alarm is skipped if
the app is not running or the computer is asleep at the configured time; it does
not wake the computer or run missed alarms later. Quitting from the tray stops the
alarm until the app is started again.

Development runs also register their executable for startup. Run the installed app
after development to update the startup entry.

## Features

- **Customizable Alarm Time**: Set any hour and minute (24-hour format)
- **URL Alarm**: Opens a browser URL at the scheduled time
- **Math Challenge**: Solve an addition problem to dismiss the red overlay
- **System Tray**: Runs in background, accessible from tray/menu bar
- **Sign-In Autostart**: Launches automatically at system startup
- **Persistent Settings**: URL and alarm time are saved between sessions
- **Volume Control**: Maximizes system volume on macOS and Windows

## Building

### Prerequisites

- Node.js and npm
- Rust 1.100+ with appropriate targets
- Tauri CLI: `npm install -g @tauri-apps/cli`

### macOS Build

**On a macOS machine (native build):**

```bash
npm install
npm run tauri build
```

The app bundle is in `src-tauri/target/release/bundle/macos/`.

**From Windows or Linux (cross-compile):**

macOS requires building on a macOS machine due to code signing and framework requirements.

### Windows Build

**On a Windows machine (native build):**

Ensure you have the Windows development tools installed:
```bash
# Using Visual Studio Build Tools or full Visual Studio with C++ support
npm install
npm run tauri build
```

The installer is in `src-tauri/target/release/bundle/msi/`.

**From macOS or Linux (cross-compile):**

You need a Windows VM or cross-compilation toolchain. The simplest approach is using a Windows VM:

```bash
# On the Windows VM
rustup target add x86_64-pc-windows-msvc
npm install
npm run tauri build
```

If using `cross` crate for Linux-to-Windows cross-compilation:

```bash
cargo install cross
rustup target add x86_64-pc-windows-gnu
npm install
npm run tauri build -- --target x86_64-pc-windows-gnu
```

### Linux Build (Bonus)

If you want to build for Linux as well:

```bash
rustup target add x86_64-unknown-linux-gnu
npm install
npm run tauri build
```

The AppImage is in `src-tauri/target/release/bundle/appimage/`.

## Development

```bash
npm run dev
```

This starts the Vite dev server and opens the Tauri development window.

