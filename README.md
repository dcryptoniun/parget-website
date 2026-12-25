# Parget Website (`parget-website`)

Official website for **[Parget](https://github.com/dcryptoniun/parget)** (`com.mayank.parget` / MSIX: `mayank.parget`).

Built in **Pure Rust** (**Leptos 0.8 + WebAssembly + Trunk + Cargo `xtask` + Handcrafted Vanilla CSS**). Zero Astro, zero React, zero Next.js.

## Features
- **Sculptable Design System**: Visitors can live-customize the website itself via the floating **Sculpt this page** dock (`Obsidian`, `Plaster / Alabaster`, `OLED Zero`, `Cedar` surface themes; `Sharp` / `Arch` / `Soft` corner relief; `Flat` / `Frosted` / `Mica` material), persisted in `localStorage`.
- **Interactive Desktop Preview Stage**: Click the Live Island to morph states (`Compact`, `Expanded`, `Thin`, `Hidden`), hover the Glass Dock for cosine magnification, switch between `Dock`, `Taskbar`, and `Top Bar`, switch Profiles (`Work`, `Gaming`, `OLED Night`, `Battery`), and cycle sculpted wallpaper surfaces.
- **`.pg*` Container Specimen Wall**: Interactive inspector for `.pgskin`, `.pgwall`, `.pgtheme`, `.pgplug`, and `.pgpack` manifests & ProgIDs (`mayank.parget.*`).
- **Multi-Page Routes**: `/`, `/packages` (live WASM search & filter), `/download` (x64, ARM64, `.scr`, samples), `/docs`, `/changelog` — all statically SEO-prerendered by `crates/xtask` with `sitemap.xml` and `robots.txt`.
- **Vercel-Ready**: `vercel.json` (WASM MIME headers, immutable caching, CSP/HSTS security headers, clean URLs) + `api/github-stats.js` edge-cached serverless endpoint.

## Local Development
```bash
rustup target add wasm32-unknown-unknown
cargo install --locked trunk

trunk serve --port 8080
```

## Production Build
```bash
trunk build --release
cargo run --package xtask -- prerender
```

## Vercel Deployment
Just import **`dcryptoniun/parget-website`** into Vercel — [vercel.json](vercel.json) automatically runs [scripts/build-vercel.sh](scripts/build-vercel.sh) (installs `rustup` + `wasm32-unknown-unknown` + static musl `trunk`, builds `dist/`, runs `xtask prerender`) and serves `dist/` with no extra secrets required.

*(Optional — faster cached builds via GitHub Actions, matching `altair-website`)*:
1. In **Project Settings → Build & Development Settings**, set **Ignored Build Step** to `exit 0`.
2. Add GitHub Actions secrets in `dcryptoniun/parget-website`: `VERCEL_TOKEN`, `VERCEL_ORG_ID`, `VERCEL_PROJECT_ID`.

## License
Dual-licensed under **MIT** or **Apache-2.0**.
