//! Pure-Rust pre-build & static SEO prerenderer for `parget-website`.
//!
//! Usage:
//! - `cargo run -p xtask -- prerender` — writes static route HTML shells + `sitemap.xml` + `robots.txt` into `dist/`.

use std::fs;
use std::path::Path;

struct RouteMeta<'a> {
    path: &'a str,
    title: &'a str,
    description: &'a str,
}

const ROUTES: &[RouteMeta<'_>] = &[
    RouteMeta {
        path: "packages",
        title: "Packages (.pg*) — Parget",
        description: "Browse .pgskin, .pgwall, .pgtheme, .pgplug, and .pgpack community bundles for Parget (com.mayank.parget).",
    },
    RouteMeta {
        path: "download",
        title: "Download — Parget for Windows x64 & ARM64",
        description: "Download Parget native Rust portable builds, standalone parget-saver.scr screensaver, and sample .pg* packs.",
    },
    RouteMeta {
        path: "docs",
        title: "Documentation — Parget",
        description: "CLI reference, .pg* package authoring, Safe Mode, Ctrl+Alt+Shift+R taskbar recovery, and Rust architecture.",
    },
    RouteMeta {
        path: "changelog",
        title: "Changelog — Parget",
        description: "Release history and roadmap for Parget (com.mayank.parget).",
    },
];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cmd = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "prerender".to_string());
    match cmd.as_str() {
        "prerender" => prerender()?,
        "sync" => {
            println!(
                "xtask sync: using public/data/site-data.json (set up live GitHub sync in CI when releases expand)."
            );
        }
        other => {
            eprintln!("Unknown xtask command '{other}'. Use 'prerender' or 'sync'.");
            std::process::exit(1);
        }
    }
    Ok(())
}

fn prerender() -> Result<(), Box<dyn std::error::Error>> {
    let dist = Path::new("dist");
    let index_html = fs::read_to_string(dist.join("index.html"))?;

    let mut urls = vec!["/".to_string()];
    for route in ROUTES {
        let dir = dist.join(route.path);
        fs::create_dir_all(&dir)?;
        let html = index_html
            .replace(
                "<title>Parget — Sculpt your Windows desktop. 100% Native Rust.</title>",
                &format!("<title>{}</title>", route.title),
            )
            .replace(
                "content=\"Parget (com.mayank.parget) is a zero-WebView, GPU-accelerated Windows desktop customization suite replacing Rainmeter, Lively Wallpaper, TranslucentTB, docks, and Dynamic Island in one native Rust engine.\"",
                &format!("content=\"{}\"", route.description),
            );
        fs::write(dir.join("index.html"), html)?;
        urls.push(format!("/{}", route.path));
    }

    let base =
        std::env::var("SITE_URL").unwrap_or_else(|_| "https://parget.vercel.app".to_string());
    let base = base.trim_end_matches('/');

    let mut sitemap = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for u in &urls {
        sitemap.push_str(&format!("  <url><loc>{base}{u}</loc></url>\n"));
    }
    sitemap.push_str("</urlset>\n");
    fs::write(dist.join("sitemap.xml"), sitemap)?;

    let robots = format!("User-agent: *\nAllow: /\nSitemap: {base}/sitemap.xml\n");
    fs::write(dist.join("robots.txt"), robots)?;

    println!(
        "xtask prerender: emitted {} route shells, sitemap.xml, and robots.txt",
        ROUTES.len()
    );
    Ok(())
}
