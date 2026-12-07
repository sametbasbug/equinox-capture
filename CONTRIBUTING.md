# Contributing / Katkı rehberi

You can report a bug, suggest an improvement, fix documentation, or send a patch. Turkish and English are both welcome. Follow the [community guidelines](CODE_OF_CONDUCT.md). For larger changes, open an issue first so we can agree on the scope. For security reports, use [private reporting](SECURITY.md).

Hata bildirimlerini, özellik önerilerini ve PR’ları Türkçe veya İngilizce yazabilirsin. Büyük değişikliklerden önce bir issue açıp kapsamı konuşalım. Yerel geliştirme komutları aşağıda.

## Run locally

1. Install [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/), Rust stable, and Node.js 24.
2. Fork the repository, clone your fork, and create a branch from `main`.
3. Install dependencies and launch the app:

   ```sh
   npm ci
   npm run tauri -- dev
   ```

A normal source run can exercise capture and settings without staging OCR. On macOS, a debug build can use Homebrew Tesseract when there is no bundled engine. For a bundled OCR build, use the same staging steps and vcpkg revision as the [macOS workflow](.github/workflows/macos-preview.yml) or [Windows workflow](.github/workflows/windows-preview.yml). Do not commit staged engines or generated build files.

Run these before opening a pull request:

```sh
npm test
npm run build
cargo test --locked --manifest-path src-tauri/Cargo.toml
git diff --check
```

The frontend build comes before the Cargo tests because Tauri embeds the generated frontend. Pull requests are checked on Windows and macOS. If you change a platform-specific path, state what you could test and what you could not.

## Where to make changes

| Path | Purpose |
|---|---|
| `src/` | Capture overlay, selection, settings, and interface strings |
| `src-tauri/src/` | Desktop capture, shortcuts, file export, clipboard, and OCR |
| `src-tauri/fixtures/` | Synthetic images and sample text for packaged OCR checks |
| `scripts/` | Build and OCR staging helpers |
| `.github/workflows/` | Pull request checks, desktop builds, and release automation |

## Open a pull request

- Keep changes focused. Describe the user-visible behavior and include your verification commands.
- Add or update tests where appropriate. For visual changes, provide a screenshot if it helps reviewers; redact private information.
- Keep the Windows and macOS experience consistent where practical. Update Turkish and English text together.
- Contributions to the original project are accepted under [AGPL-3.0-only](LICENSE). Keep existing attribution and call out any new third-party code or assets with a separate license.
