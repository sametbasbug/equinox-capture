# Capture managed distribution

Capture follows Equinox Local's workflow structure. Applicable pull requests run CodeQL, with a text-only Docs check for documentation changes. There is no committed test suite. When app changes reach main, CI prepares exact-SHA native candidates. Publication to Capture's Cloudflare R2 bucket waits for Samet Başbuğ's review in the main-only Capture deployment environment. It does not publish to GitHub Releases. Manual CI runs are candidate-only. If a toolchain or OCR dependency changes, use CI's `prepare_cache` option on main to prepare those two sets in parallel; the package path uses verified caches and does not rebuild cold dependencies.

## Release integrity

- The installer uses the standard platform tools; no system-wide Node installation, administrator access, certificate purchase, or security policy changes are required by this design.
- The signed manifest carries version, source commit, target, exact byte count, and SHA-256. The public key is pinned in both bootstraps. Neither an unsigned manifest nor a corrupted package is accepted.
- Publication writes immutable, exact-commit objects first with conditional creation, and then reads them back. The mutable selector is updated last with a conditional write so no incomplete snapshot becomes current.
- The ZIP selector covers all four targets. Frozen legacy selectors are retained for older clients; they never point to a ZIP under an executable filename.
- A release manifest signature authenticates the download. It is not Windows Authenticode or Apple Developer ID/notarization. SmartScreen, Gatekeeper, organizational script policy, and normal first-run permission prompts still apply.
- Run the same bootstrap to update or reinstall; quit the app first. Existing Capture settings and OCR language data stay in their ordinary location. From 0.2.2, Settings → Update and the two bootstraps use the same signed full ZIP packages. Install 0.2.2 or later once from the current bootstrap to switch from the legacy channel. It does not fetch intermediate versions or run in the background. Earlier releases can update via the Terminal or PowerShell bootstrap.

## Domain compatibility

Capture 0.3.6 and later request updates from `https://capture.sametbasbug.com`. Versions on the ZIP channel through 0.3.5 request the same selector and packages from `https://capture.sametbasbug.dev` and reject redirects. Both hosts must continue serving `/install/*`, `/latest/*`, and `/snapshots/*` directly from the same distribution bucket; only ordinary website paths are redirected. The signed protocol contains no hostname. Older installed apps verify the bridge package with their existing key; after updating, their next check uses the new host. Legacy non-ZIP selectors remain frozen and retain their original objects.

## Storage lifecycle

The publisher and pruner serialize through the same GitHub Actions concurrency group. Retention runs after successful candidate workflows and daily; manual dispatch defaults to dry-run. It recognizes only exact Capture snapshot keys and refuses unfamiliar inventory, malformed live manifests, or incomplete live packages. It keeps each live snapshot plus the two most recent complete alternatives for each format, with a 24-hour grace period for all recent uploads. Unreferenced older packages and partial uploads are removed. A 1 GiB snapshot budget prevents the publisher from filling the account's storage allowance. No older Equinox Local or unrelated account objects are in scope.

Project administration: the R2 account ID is a GitHub environment variable; the two R2 S3 credentials and independent release signing key are GitHub environment secrets. R2 credentials must be scoped to Capture's bucket only. Keep the release secret out of source, artifacts, and logs. A key change requires issuing new bootstraps as well. Publish cannot be safely completed if the GitHub main commit has moved; rerun from the new main HEAD.
