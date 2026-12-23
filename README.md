<p align="center">
  <img src="assets/logo.svg" width="136" height="136" alt="rsnap logo" />
</p>

<h1 align="center">rsnap</h1>

<p align="center">
  <strong>Ultra-low-latency SOCD / Snap Tap keyboard manager written in Rust</strong><br/>
  Interactive multi-layout visual keyboard • Unlimited key pairs &amp; multi-key groups • Universal Windows Virtual-Key support • Native System Tray
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-F97316.svg" alt="MIT License" /></a>
  <img src="https://img.shields.io/badge/platform-Windows-0EA5E9.svg" alt="Windows" />
  <img src="https://img.shields.io/badge/built_with-Rust-EA580C.svg" alt="Built with Rust" />
</p>

---

## Overview

**`rsnap`** is a lightweight, open-source desktop SOCD (*Simultaneous Opposing Cardinal Directions* / *Snap Tap* / *Rappy Snappy*) cleaner and universal key-group manager built natively in **Rust**.

It runs its low-level `WH_KEYBOARD_LL` & `WH_MOUSE_LL` input engine on a dedicated `THREAD_PRIORITY_HIGHEST` thread (`< 0.05ms` processing overhead) with atomic `SendInput` packets (`Virtual-Key` + `Hardware ScanCode` + `Extended Key` flags), paired with a smooth-animated studio UI featuring **8 selectable interactive keyboard layouts**, crisp **Bootstrap Icons**, and seamless **Windows System Tray** background operation.

## Key Features

- **Effortless Unlimited Key Pairing & Multi-Key Groups**
  - **Quick-Pair Directly on the Visual Keyboard:** Click any 2 keycaps on the keyboard diagram (e.g. `A` then `D`, `W` then `S`, `Left` then `Right`) to create a color-coded SOCD pair in one second.
  - **Left-Click to Rebind, Right-Click to Unbind:** Click any mapped keycap to replace it via physical keypress or diagram click; right-click to remove it immediately.
  - **2-Key Pairs & N-Key Groups:** Expand any pair into a 3-key, 4-key, or N-key priority group via `+ Tombol`, or use 1-click Quick Presets.
- **8 Selectable Interactive Keyboard Layouts**
  - `60% Mini` (61 keys) • `65% Arrows` (68 keys) • `75% Compact` (84 keys) • `80% TKL (ANSI)` (87 keys) • `80% TKL (ISO)` (88 keys with 2-row ISO Enter & `ISO < > |`) • `96% Compact` (100 keys) • `100% Full Size` (104 keys) • `Extended Pro` (128 keys with `F13–F24`, Media, & Mouse extra buttons).
  - Smooth tactile keycap press travel, active LED underglow, and real-time `HOLD` suppression indicators.
- **Compatible with Every Key (`0x03` – `0xFE` + Extended Keys)**
  - Full Left/Right modifier separation (`LShift`/`RShift`, `LCtrl`/`RCtrl`, `LAlt`/`RAlt`, `LWin`/`RWin`) and distinct `Main Enter` vs `Numpad Enter`.
  - Live physical key capture, searchable **250+ Virtual-Key Catalog**, and custom **Hex VK** binding (`0x03..0xFE`), plus extra mouse buttons (`MMB`, `MB4`, `MB5`).
- **4 SOCD Resolution Modes per Group**
  - **rsnap (Last Input Priority):** Latest pressed key takes immediate priority; releasing it restores any still-held previous key.
  - **SOCD Neutral (Null):** Holding 2+ keys in a group outputs neutral (all released) until only one remains held.
  - **First Input Lock:** First held key locks out opposing keys until released.
  - **Key #1 Priority:** First configured key in the group always wins conflicts.
- **Native Windows System Tray Integration**
  - Closing the window (`[X]`) minimizes `rsnap` cleanly to the Windows System Tray with `0%` background GPU overhead while keeping SOCD hooks active.
  - Left-click the tray icon to restore the window; right-click for quick **SOCD ON/OFF** toggle or **Quit**.
- **Profiles, Global Hotkey & Themes**
  - Multiple game profiles with JSON Import/Export, configurable in-game global toggle hotkey (default: `Scroll Lock`), Dark & Light studio themes, and a built-in real-time SOCD counter-strafe tester.

## Build & Run

### Prerequisites
- Windows 10 / 11
- [Rust toolchain](https://rustup.rs/) (`stable`)

### Compile Release Binary
```powershell
cargo build --release
.\target\release\rsnap.exe
```

### Run Unit Tests
```powershell
cargo test
```

> **Note on Elevated Games & Fair Play:** If a game runs with Administrator privileges, launch `rsnap.exe` as **Run as Administrator** so Windows allows low-level hooks and `SendInput` to interact with that game window. Always respect the fair-play rules of competitive titles (some games restrict SOCD/Snap Tap automation in official matchmaking).

## License

Licensed under the [MIT License](LICENSE) — Copyright (c) 2026 [saa](https://github.com/saadesuuuuu).
