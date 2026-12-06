# Equinox Capture

A minimal, local screenshot tool for Windows and macOS. [Türkçe](../README.md)

![A selection and the annotation toolbar in Equinox Capture](capture-preview.png)

*The real capture interface over a sample desktop.*

Select a region, mark it up if you like, then copy it or save it as a PNG. **Metni al** (Copy text) reads Turkish and English text in the selection and copies it to the clipboard. Screenshots and text stay on your machine. No account or telemetry.

## Try the preview

- **Windows x64:** Open a successful [Windows preview](https://github.com/sametbasbug/equinox-capture/actions/workflows/windows-preview.yml) run and download the `equinox-capture-windows-x64-preview` artifact. Extract the entire ZIP and run `portable/equinox-capture.exe`. OCR and both language models are bundled.
- **macOS 14+:** Run from source. Grant Screen Recording permission on first use. OCR currently uses Homebrew Tesseract; bundling the macOS engine is still in progress.

These are unsigned development builds. Mixed-DPI configurations and Windows ARM64 have not been validated.

| Action | Shortcut or control |
| --- | --- |
| Start a capture | Windows: `Ctrl+Shift+2` · macOS: `⌘⇧2` · or the tray/menu bar |
| Copy the image | **Kopyala** or `Enter` |
| Save a PNG | **Kaydet** |
| Copy text | **Metni al** |
| Cancel | `Esc` |

Drag inside the selection to move it, or drag the handles to resize it. The toolbar offers pen, arrow, line, rectangle, ellipse, text, pixelation, and undo.

## Development

Install [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/), Rust stable, and Node.js 24.

```sh
npm ci
npm test
npm run tauri -- dev
```

The UI uses TypeScript and Canvas. Rust handles the desktop integration, with ScreenCaptureKit on macOS and XCap on Windows. Offline OCR uses [Tesseract](https://github.com/tesseract-ocr/tesseract) with [tessdata_fast 4.1.0](https://github.com/tesseract-ocr/tessdata_fast/tree/4.1.0). See the [language-model license](../src-tauri/ocr/LICENSE); Windows packages also ship dependency notices.

[Report a bug](https://github.com/sametbasbug/equinox-capture/issues/new/choose) with the build link, operating system, and steps to reproduce it.
