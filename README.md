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

## Vercel Deployment (matches `altair-website`)
1. Import `dcryptoniun/parget-website` into Vercel.
2. In **Project Settings → Build & Development Settings**:
   - **Framework Preset:** `Other`
   - **Output Directory:** `dist`
   - **Ignored Build Step:** `exit 0` (so GitHub Actions handles cached Rust/WASM builds)
3. Add repository secrets in GitHub: `VERCEL_TOKEN`, `VERCEL_ORG_ID`, `VERCEL_PROJECT_ID`.

## License
Dual-licensed under **MIT** or **Apache-2.0**.
