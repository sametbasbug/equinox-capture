<div align="center">
  <img src="docs/banner.webp" alt="Equinox Capture" width="100%" />

  <p>Fast screenshots, annotations, and offline OCR for Windows and macOS.</p>

  [![GitHub Release](https://img.shields.io/github/v/release/sametbasbug/equinox-capture?label=Release&color=7358e8)](https://github.com/sametbasbug/equinox-capture/releases/latest) [![CI](https://github.com/sametbasbug/equinox-capture/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/sametbasbug/equinox-capture/actions/workflows/ci.yml) [![License: AGPL-3.0](https://img.shields.io/badge/license-AGPL--3.0-3f9e88)](LICENSE) ![Platforms](https://img.shields.io/badge/macOS%20%2B%20Windows-ARM64%20%2F%20x64-38465d)

  **[Install](#install-equinox-capture)** · **[Features](#what-you-can-do)** · **[Quick start](#quick-start)** · **[Documentation](#documentation)** · **[Türkçe](docs/README.tr.md)**
</div>

---

## Install Equinox Capture

One command per platform. No Node.js or compiler tools required.

### macOS: Apple Silicon and Intel

**macOS 14 or later.** Run in Terminal:

```bash
curl -fsS https://capture.sametbasbug.dev/install/install-equinox-capture.sh | /bin/bash
```

If macOS asks for screen recording permission on the first capture, allow Capture in System Settings.

### Windows: x64 and ARM64

**Windows 10/11 x64 or Windows 11 ARM64.** Run in PowerShell:

```powershell
irm https://capture.sametbasbug.dev/install/install-equinox-capture.ps1 | iex
```

PowerShell installs the verified ZIP directly into your user profile; it does not run a setup executable. If you have the older setup-based Windows installation, quit it and remove that older entry from **Settings → Apps** before switching. Leave app data untouched to keep your preferences and OCR languages. To remove a direct installation, use **Settings → Apps → Installed apps → Equinox Capture** after quitting the app.

The installer downloads the package for your platform and verifies its signed manifest and SHA-256 hash. You can [inspect the installer source](scripts/distribution/) before running it.

**Updates:** Use **Settings → Update**. On Windows 0.2.2, 0.2.6, or 0.3.0, quit Capture and rerun the installation command once. Do not uninstall first. Updates download the full package, so you can skip intermediate versions. On older versions, quit Capture and rerun the installation command. Your settings and OCR language packs are preserved.

[GitHub Releases](https://github.com/sametbasbug/equinox-capture/releases) contains source archives only. To install the app, use the command above.

## What you can do

| Feature | What it does |
| --- | --- |
| **Select and annotate a region** | Move or resize the selection. Use pen, arrow, line, rectangle, ellipse, text, and pixelation tools. |
| **Capture a window** | Switch to Window mode, point at a visible window, and click to select it. The usual annotation and OCR tools still work. |
| **Pin an image** | Keep the selection, including annotations and pixelation, above other windows without saving a file. Drag, resize, or close it at any time. |
| **Copy or save** | Copy the image to your clipboard or save it as PNG/JPEG with a timestamp or a custom name and the first free number. Assign a separate shortcut to save the display under the pointer without opening the selector. |
| **Copy text offline** | Turkish and English are included. Download Japanese, Korean, Simplified Chinese, or Traditional Chinese individually under **Settings → Text recognition → Language packs**. |
| **Set your own shortcuts** | Ctrl and Shift are optional. Windows supports `Numpad 5` in both Num Lock states. Set your save folder, image format, and interface language. |

Screenshots and recognized text stay on your device. No account or telemetry. OCR can enlarge small text without altering the saved image and join paragraphs split across lines by the layout.

![Equinox Capture region selection and annotation toolbar](docs/capture-preview.png)

## Quick start

| Action | Shortcut or control |
| --- | --- |
| Capture a region | Windows: `Ctrl+Shift+2` · macOS: `⌘⇧2` |
| Capture a window | Choose **Window** or press `W` in the selector, then click the window. Set an optional global shortcut in Settings. |
| Pin the image | Click the pin icon in the selection toolbar. |
| Copy the image | **Copy** or `Enter` |
| Copy immediately after selecting | Drag while holding `Ctrl` on Windows or `⌘` on macOS |
| Save the image | **Save** or `Ctrl/Cmd+S` |
| Select the full screen | `Ctrl/Cmd+A` |
| Copy text | **Copy text** |
| Cancel | `Esc` |

Open Settings from the system tray on Windows or the menu bar on macOS. On Windows, left-click the tray icon to start a capture or right-click it to open the menu.

## Documentation

| Guide | What you’ll find |
| --- | --- |
| [Install and update](docs/install.md) | System requirements and platform commands |
| [Distribution](docs/distribution.md) | Signed packages, release approval, and package retention |
| [Changelog](CHANGELOG.md) | What changed in each version |
| [Contributing](CONTRIBUTING.md) · [Open an issue](https://github.com/sametbasbug/equinox-capture/issues/new/choose) | Local development, bug reports, and suggestions |
| [Security](SECURITY.md) · [Third-party notices](THIRD_PARTY_NOTICES.md) | Private vulnerability reporting and component licenses |

## For developers

UI: TypeScript and Canvas. Desktop: Rust and Tauri 2. Capture: ScreenCaptureKit on macOS, XCap on Windows. See the [contribution guide](CONTRIBUTING.md) for local build prerequisites.

Equinox Capture is licensed under [GNU AGPL v3.0](LICENSE).
