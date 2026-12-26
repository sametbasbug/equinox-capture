# Contributing

You can report a bug, suggest an improvement, fix documentation, or send a patch. Turkish and English are both welcome. Follow the [community guidelines](CODE_OF_CONDUCT.md). For larger changes, open an issue first so we can agree on the scope. For security reports, use [private reporting](SECURITY.md).

## Run locally

1. Install [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/), Rust stable, and Node.js 26.
2. Fork the repository, clone your fork, and create a branch from `main`.
3. Install dependencies and launch the app:

   ```sh
   npm ci
   npm run tauri -- dev
   ```

A normal source run can exercise capture and settings without staging OCR. On macOS, a debug build can use Homebrew Tesseract when there is no bundled engine. For a bundled OCR build, use the same staging steps and vcpkg revision as the [native CI workflow](.github/workflows/ci.yml). Do not commit staged engines or generated build files.

Run these before opening a pull request:

```sh
npm run build
git diff --check
```

Pull requests run CodeQL and lightweight documentation checks when relevant. Native packages are built on main and require an approval before publication. For platform-specific changes, describe what you verified locally. Keep manual verification fixtures and output out of the repository.

For a cold Windows OCR baseline, dispatch CI on main with
`prepare_windows_ocr_base=true` first, then with `prepare_cache=true`. This
prepares codec archives separately and keeps each preparation job within the
five-minute deadline. Neither mode publishes a release. Retry the exact Main
candidate only after preparation succeeds.

## Where to make changes

| Path | Purpose |
|---|---|
| `src/` | Capture overlay, selection, settings, and interface strings |
| `src-tauri/src/` | Desktop capture, shortcuts, file export, clipboard, and OCR |
| `scripts/` | Build and OCR staging helpers |
| `.github/workflows/` | Pull request checks, desktop builds, and release automation |

## Open a pull request

- Keep changes focused. Describe the user-visible behavior and include your verification commands.
- For visual changes, provide a screenshot if it helps reviewers; redact private information.
- Keep the Windows and macOS experience consistent where practical. Write repository documentation in English by default. Keep existing Turkish translations in sync when changing the English originals.
- Contributions to the original project are accepted under [AGPL-3.0-only](LICENSE). Keep existing attribution and call out any new third-party code or assets with a separate license.

## Türkçe

Hata bildirimlerini, özellik önerilerini ve PR’ları Türkçe veya İngilizce yazabilirsin. Büyük değişikliklerden önce bir issue açıp kapsamı konuşalım. Yerel geliştirme komutları yukarıdaki “Run locally” bölümünde.
