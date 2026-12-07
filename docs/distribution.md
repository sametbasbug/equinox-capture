# Capture managed distribution

Capture follows Equinox Local's workflow structure. Applicable pull requests run CodeQL, with a text-only Docs check for documentation changes. There is no committed test suite. When app changes reach main, CI prepares exact-SHA native candidates. Publication to Capture's Cloudflare R2 bucket waits for Samet Başbuğ's review in the main-only Capture deployment environment. It does not publish to GitHub Releases. Manual CI runs are candidate-only. If a toolchain or OCR dependency changes, use CI's `prepare_cache` option on main to prepare those two sets in parallel; the package path uses verified caches and does not rebuild cold dependencies.

## Release integrity

- The installer uses the standard platform tools; no system-wide Node installation, administrator access, certificate purchase, or security policy changes are required by this design.
- The signed manifest carries version, source commit, target, exact byte count, and SHA-256. The public key is pinned in both bootstraps. Neither an unsigned manifest nor a corrupted package is accepted.
- Publication writes immutable, exact-commit objects first with conditional creation, and then reads them back. The mutable selector is updated last with a conditional write so no incomplete snapshot becomes current.
- The Windows ARM64 channel has its own signed selector so existing x64 and Mac updaters keep their original manifest format. Both live selectors are protected by retention.
- A release manifest signature authenticates the download. It is not Windows Authenticode or Apple Developer ID/notarization. SmartScreen, Gatekeeper, organizational script policy, and normal first-run permission prompts still apply.
- Run the same bootstrap to update or reinstall; quit the app first. Existing Capture settings and OCR language data stay in their ordinary location. From 0.2.0, Settings → Update can check, download and install the same signed full package. It does not fetch intermediate versions or run in the background. Earlier releases can update via the Terminal or PowerShell bootstrap.

## Storage lifecycle

The publisher and pruner serialize through the same GitHub Actions concurrency group. Retention runs after successful candidate workflows and daily; manual dispatch defaults to dry-run. It recognizes only exact Capture snapshot keys and refuses unfamiliar inventory, malformed live manifests, or incomplete live packages. It keeps the live snapshot plus two most recent complete alternatives, with a 24-hour grace period for all recent uploads. Unreferenced older packages and partial uploads are removed. A 1 GiB snapshot budget prevents the publisher from filling the account's storage allowance. No older Equinox Local or unrelated account objects are in scope.

Project administration: the R2 account ID is a GitHub environment variable; the two R2 S3 credentials and independent release signing key are GitHub environment secrets. R2 credentials must be scoped to Capture's bucket only. Keep the release secret out of source, artifacts, and logs. A key change requires issuing new bootstraps as well. Publish cannot be safely completed if the GitHub main commit has moved; rerun from the new main HEAD.
