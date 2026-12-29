# Changelog

## 0.3.6

- Move the product website, installers, and in-app update checks to `capture.sametbasbug.com`. Existing installations using the previous domain can still receive this update.

## 0.3.5

- Update native capture, OCR, and frontend dependencies.
- Update website dependencies and address vulnerable SVG tooling transitives.

## 0.3.4

- Recover a continuous paragraph when OCR splits punctuation into extra lines in a compact text selection.

## 0.3.3

- Join wrapped OCR text in narrow chat bubbles without removing genuine paragraph breaks.

## 0.3.2

- On first launch, follow the system’s preferred supported interface language. Existing language choices are kept.
- Show a thin, contrasting border around pinned images without changing the image itself.
- Reduce unnecessary overlay work while dragging, moving, and resizing a capture selection.

## 0.3.1

- Fix in-app Windows updates failing before PowerShell started. Existing affected versions can run the official installation command once to update in place without losing settings or OCR packs.

## 0.3.0

- Select a visible window by hovering over it and clicking, then use the usual annotation, copy, save, and OCR tools.
- Pin the finished capture above other windows without saving a file. Move, resize, or close it when you’re done.

## 0.2.6

- Choose whether Capture starts in the background at sign-in on Windows and macOS.
- See a directional resize cursor when hovering over selection edges and corners.

## 0.2.5

- Return to the Update tab and confirm the installed version after a supported in-app upgrade.
- Uninstall from the Update tab on Windows and macOS, with confirmation. Uninstall removes preferences and downloaded OCR packs but keeps saved screenshots.

## 0.2.4

- Keep timestamped screenshot filenames or use a custom name with the smallest unused number in the destination folder, on Windows and macOS.
- Edit the suggested filename in the save dialog. Existing files are not overwritten.

## 0.2.3

- Add a Windows desktop shortcut and allow uninstall while Capture is running.
- Fix Windows in-app updater startup. Updating from Windows 0.2.2 requires running the install command once.

## 0.2.2

- Install and update from verified full ZIP archives, without launching a Windows setup executable.
- Use the current installation command once to switch from the old distribution channel.

## 0.2.1

- Added a native Windows ARM64 package, including offline OCR and in-app updates.
- Reduced production packaging time and stopped duplicate automatic preview builds.

## 0.2.0

- Added a Settings → Update tab for Windows and macOS, with download progress and signed full-package updates.
- Updates preserve preferences and OCR language data and do not require intermediate releases.

## 0.1.0 · 2026-12-07

First public release of Equinox Capture.

- Region capture, annotations, PNG/JPEG export, and image copying on Windows and macOS.
- Configurable area and full-screen shortcuts, including unmodified keys and Windows Numpad 5 in both Num Lock states.
- Offline Turkish and English OCR. Optional Japanese, Korean, Simplified Chinese, and Traditional Chinese packs.
- Small-text OCR scaling and automatic joining of clearly wrapped prose.
- Turkish and English interface, grouped settings, and a new app icon.
- Windows x64 installer and portable builds; Apple Silicon and Intel builds for macOS 14 or newer.

The original setup bundles were withdrawn. The source tag remains published.
