<img src="banner.webp" alt="Equinox Capture" width="100%">

<h1 align="center">Equinox Capture</h1>
<p align="center">A lightweight, local screenshot tool for Windows and macOS.</p>
<p align="center">
  <a href="https://github.com/sametbasbug/equinox-capture/releases/tag/v0.1.0">Download</a> ·
  <a href="../README.md">Türkçe</a> ·
  <a href="../CONTRIBUTING.md">Contribute</a> ·
  <a href="../LICENSE">AGPL-3.0</a>
</p>

Select a region, mark it up, copy it, or save it as PNG or JPEG. **Copy text** reads the selected image offline. Screenshots and recognized text stay on your device. No account or telemetry.

![Region selection and annotation toolbar on a sample desktop](capture-preview.png)

## Download

Choose the package for your computer under **Assets** on the [Equinox Capture v0.1.0 release](https://github.com/sametbasbug/equinox-capture/releases/tag/v0.1.0). No GitHub account is required.

| Platform | Package |
|---|---|
| Windows x64 | Installer or portable ZIP. For the portable build, extract the entire ZIP before launching. Windows needs WebView2. |
| macOS 14+ | ZIP for Apple Silicon (arm64) or Intel (x64). Unzip and move the app to Applications. Grant Screen Recording permission on the first capture. |

There is no separate Windows ARM64 build. This first release is not distribution-signed or notarized, so the operating system may display a warning. Download only from the official GitHub release above. SHA-256 checksums are included alongside the release assets.

## Quick start

| Action | Shortcut or control |
|---|---|
| Capture a region | Windows: `Ctrl+Shift+2` · macOS: `⌘⇧2` · or the tray/menu bar |
| Copy the image | **Copy** or `Enter` |
| Copy immediately after selecting | Drag while holding `Ctrl` on Windows or `⌘` on macOS |
| Save the image | **Save** or `Ctrl/Cmd+S` |
| Select the full screen | `Ctrl/Cmd+A` |
| Copy text | **Copy text** |
| Cancel | `Esc` |

Drag inside the selection to move it or drag the handles to resize it. The toolbar offers pen, arrow, line, rectangle, ellipse, text, pixelation, and undo. On Windows, left-click the tray icon to start a capture, or right-click it for the menu.

Open **Settings** from the tray or menu bar to configure shortcuts, save folder, PNG/JPEG format, direct save, cursor visibility, or interface language. On Windows, the `Numpad 5` shortcut works in either Num Lock state. A separate **Save full screen** shortcut can save the display under the pointer without opening the selector.

### Offline OCR

Turkish and English come preinstalled. Download Japanese, Korean, Simplified Chinese, or Traditional Chinese separately from **Settings → Text recognition → Language packs**. Once downloaded, a language works offline. The interface language and OCR language can be set independently.

Small selections are enlarged for OCR without changing the saved image. Clear visual line wraps within prose are joined; ambiguous line breaks stay in place.

## Development and support

The UI uses TypeScript and Canvas. Rust and Tauri 2 handle desktop integration. Capture uses ScreenCaptureKit on macOS and XCap on Windows.

- [Contribution and local build guide](../CONTRIBUTING.md)
- [Report a bug or suggest a feature](https://github.com/sametbasbug/equinox-capture/issues/new/choose)
- [Report a vulnerability privately](../SECURITY.md)
- [License and third-party notices](../THIRD_PARTY_NOTICES.md)

Equinox Capture is distributed under the [GNU AGPL v3.0](../LICENSE). Third-party components retain their own licenses.
