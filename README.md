<p align="center">
  <img src="assets/logo.svg" width="128" height="128" alt="rsnap logo" />
</p>

<h1 align="center">rsnap</h1>

<p align="center">
  Simple, low-latency SOCD / Snap Tap keyboard manager in Rust for Windows and Linux.
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-E06C2A.svg" alt="MIT License" /></a>
  <img src="https://img.shields.io/badge/platform-Windows%20%7C%20Linux-52525B.svg" alt="Windows and Linux" />
  <img src="https://img.shields.io/badge/rust-stable-E06C2A.svg" alt="Built with Rust" />
</p>

---

<p align="center">
  <img src="assets/screenshot.png" alt="rsnap screenshot" width="100%" />
</p>

## Features

- Dark black and gray UI with smooth keycap and switch animations.
- 8 keyboard layouts: 60%, 65%, 75%, TKL ANSI, TKL ISO, 96%, 100%, and Extended (F13 to F24, media, mouse buttons).
- Unlimited key pairs and multi-key groups. Left click two keys to pair them, left click a mapped key to rebind, right click to remove.
- Full key compatibility with left and right modifier separation, distinct Main Enter and Numpad Enter, searchable key catalog, and custom hex VK binding.
- 4 SOCD modes: Last Input, Neutral, First Input, and Key 1 Priority.
- System tray support on Windows (Win32) and Linux (StatusNotifierItem via D-Bus). Closing the window keeps rsnap running in the tray.
- Multiple profiles with JSON import and export, global toggle hotkey (default Scroll Lock), and a live event monitor.

## Build and Run

### Windows
```powershell
cargo build --release
.\target\release\rsnap.exe
```

If a game runs as Administrator, run `rsnap.exe` as Administrator so Windows allows input hooks.

### Linux
Install development headers first (Debian/Ubuntu example):
```bash
sudo apt install libx11-dev libxcursor-dev libxrandr-dev libxi-dev libxkbcommon-dev libwayland-dev libgl1-mesa-dev libdbus-1-dev
```

Build and run:
```bash
cargo build --release
./target/release/rsnap
```

The Linux backend reads keyboards from `/dev/input/event*` and emits processed events via `/dev/uinput`. Make sure your user is in the `input` group and has write access to `/dev/uinput` (or add a udev rule):
```bash
sudo usermod -aG input $USER
```

## Config Location

- Windows: `%APPDATA%\rsnap\config.json`
- Linux: `$XDG_CONFIG_HOME/rsnap/config.json` or `~/.config/rsnap/config.json`

## License

MIT License. Copyright (c) 2026 [saa](https://github.com/saadesuuuuu).
