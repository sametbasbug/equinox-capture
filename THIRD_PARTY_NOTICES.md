# Third-party notices

Equinox Capture's original code is licensed under [AGPL-3.0-only](LICENSE). This does not replace licenses on third-party components.

| Component | Source and notice |
|---|---|
| Tesseract OCR | [Upstream source and license](https://github.com/tesseract-ocr/tesseract). The release packaging stages the license alongside the engine. |
| Leptonica and other bundled OCR dependencies | [Leptonica source and license](https://github.com/DanBloomberg/leptonica). Platform staging scripts collect the component notices under `ocr/engine/licenses/` in the application resources. |
| Built-in Turkish and English OCR models | [tessdata_fast 4.1.0](https://github.com/tesseract-ocr/tessdata_fast/tree/4.1.0); [bundled Apache-2.0 text](src-tauri/ocr/LICENSE). |
| Optional Japanese, Korean and Chinese OCR models | [Pinned tessdata_fast source and license](https://github.com/tesseract-ocr/tessdata_fast/tree/87416418657359cb625c412a48b6e1d6d41c29bd); the app verifies these downloads with SHA-256. |

See [Cargo.lock](src-tauri/Cargo.lock), [package-lock.json](package-lock.json), and [vcpkg.json](vcpkg.json) for pinned dependency inputs. The platform-specific [staging scripts](scripts/) describe how to build the OCR engine and collect its notices. The matching Equinox Capture source archive is available from each [GitHub release](https://github.com/sametbasbug/equinox-capture/releases).
