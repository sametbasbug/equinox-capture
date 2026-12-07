# Equinox Capture

A minimal, local screenshot tool for Windows and macOS. [Türkçe](../README.md)

![A selection and the annotation toolbar in Equinox Capture](capture-preview.png)

*The real capture interface over a sample desktop.*

Select a region, mark it up if you like, then copy it or save it as a PNG. **Metni al** (Copy text) reads Turkish and English text in the selection and copies it to the clipboard. Screenshots and text stay on your machine. No account or telemetry.

## Try the preview

- **Windows x64:** Open a successful [Windows preview](https://github.com/sametbasbug/equinox-capture/actions/workflows/windows-preview.yml) run and download the `equinox-capture-windows-x64-preview` artifact. Extract the entire ZIP and run `portable/equinox-capture.exe`. OCR and both language models are bundled.
- **macOS 14+:** Choose the Apple Silicon (arm64) or Intel (x64) artifact from [macOS preview](https://github.com/sametbasbug/equinox-capture/actions/workflows/macos-preview.yml), then extract the ZIP inside it. The OCR engine and both language models are included. Grant Screen Recording permission on first use.

Both platforms share the same toolbar for capture, annotation, PNG export, clipboard, and offline OCR.

These are development builds without distribution signatures. Mixed-DPI configurations and Windows ARM64 have not been validated.

| Action | Shortcut or control |
| --- | --- |
| Start a capture | Windows: `Ctrl+Shift+2` · macOS: `⌘⇧2` · or the tray/menu bar |
| Copy the image | **Kopyala** or `Enter` |
| Copy immediately after selecting | Hold `Ctrl` on Windows or `⌘` on macOS while dragging |
| Save a PNG | **Kaydet** |
| Copy text | **Metni al** |
| Cancel | `Esc` |

Drag inside the selection to move it, or drag the handles to resize it. The toolbar offers pen, arrow, line, rectangle, ellipse, text, pixelation, and undo.

Open **Ayarlar…** from the tray or menu bar to record a single key or a combination (e.g. Numpad 5), copy immediately after selecting, choose the save folder and PNG/JPEG format, skip the save dialog, or set the OCR language. On Windows, Numpad 5 registers for both Num Lock states.

You can restore the last selection when the display layout is unchanged, or include the mouse pointer. Set a separate **Save full screen** shortcut and choose a save folder to save the display under the pointer without opening the selector. The interface language (Turkish or English) is independent from the OCR language.

## Development

Install [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/), Rust stable, and Node.js 24.

```sh
npm ci
npm test
npm run tauri -- dev
```

For everyday changes, run `npm test` and `npm run build` locally. Pull requests run Windows and macOS source checks. On Windows, **Run workflow** builds the portable preview by default. Select **Also build and test the NSIS installer** when you need an installer and its install/uninstall smoke test. Changes to the build inputs on `main` warm the shared Windows build and OCR caches without publishing a package.

The UI uses TypeScript and Canvas. Rust handles the desktop integration, with ScreenCaptureKit on macOS and XCap on Windows. Offline OCR uses [Tesseract](https://github.com/tesseract-ocr/tesseract) with [tessdata_fast 4.1.0](https://github.com/tesseract-ocr/tessdata_fast/tree/4.1.0). See the [language-model license](../src-tauri/ocr/LICENSE); the packages also ship dependency notices. Source-only macOS development can use Homebrew Tesseract if a bundled engine is not staged.

[Report a bug](https://github.com/sametbasbug/equinox-capture/issues/new/choose) with the build link, operating system, and steps to reproduce it.
