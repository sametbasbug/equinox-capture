# Equinox Capture website

The static product site lives here, alongside the desktop source but with a
separate npm manifest and lockfile. The default page is English; Turkish is
available at `/tr/`. The logo and app preview come from the repository’s
existing assets.

## Develop

From the repository root, using Node.js 26:

```sh
npm ci --prefix website
npm run dev --prefix website
npm run build --prefix website
npm run preview --prefix website
```

Astro outputs `website/dist/` for a static host. Do not serve a single-page-app
fallback: missing pages, installer URLs, and missing release objects should
retain their actual HTTP status.

## Hosting

The canonical host is `capture.sametbasbug.com`. Both hosts serve signed
desktop distribution files from the same bucket. The site and package storage are independent.
Deploy or route the static HTML and Astro's `/_astro/` assets without replacing
the existing distribution paths. In particular, preserve installer, signed
manifest, release package, and range-request behavior. A static build does
not deploy the site or modify DNS, Cloudflare R2, the signing pipeline, or
installer scripts.

Redirect the old website to the canonical host with its path and query intact,
but leave `/install/*`, `/latest/*`, and `/snapshots/*` on the old host
serving the actual objects directly. Missing objects must remain 404; never
serve HTML for a distribution request.
