use serde::Deserialize;

pub const SITE_DATA_JSON: &str = include_str!("../../../public/data/site-data.json");

#[derive(Debug, Clone, Deserialize)]
pub struct SiteData {
    #[allow(dead_code)]
    pub version: String,
    pub tag: String,
    #[allow(dead_code)]
    pub repo: String,
    pub package_id: String,
    pub msix_identity: String,
    pub release_url: String,
    pub assets: Vec<ReleaseAsset>,
    pub packages: Vec<PackageItem>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ReleaseAsset {
    pub name: String,
    pub arch: String,
    pub kind: String,
    pub description: String,
    pub url: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PackageItem {
    pub id: String,
    pub kind: String,
    pub name: String,
    pub author: String,
    pub version: String,
    pub description: String,
    pub tags: Vec<String>,
    pub capabilities: Vec<String>,
    pub verified: bool,
}

pub fn load_embedded_site_data() -> SiteData {
    serde_json::from_str(SITE_DATA_JSON).expect("embedded site-data.json must be valid")
}

#[derive(Debug, Clone, Copy)]
pub struct Specimen {
    pub ext: &'static str,
    pub role: &'static str,
    pub prog_id: &'static str,
    pub replaces: &'static str,
    pub contents: &'static str,
    pub snippet: &'static str,
}

pub const SPECIMENS: &[Specimen] = &[
    Specimen {
        ext: ".pgskin",
        role: "Widget & Meter Pack",
        prog_id: "mayank.parget.pgskin",
        replaces: "Rainmeter .rmskin",
        contents: "manifest.toml, skin.toml, fonts/, icons/, audio-reactive meters",
        snippet: r#"kind = "skin"
id = "core.system-pulse"
name = "System Pulse"
version = "1.0.0"
author = "Mayank Meena"
entry = "skin.toml"
capabilities = ["read_sensors", "audio_fft"]"#,
    },
    Specimen {
        ext: ".pgwall",
        role: "Live Wallpaper Bundle",
        prog_id: "mayank.parget.pgwall",
        replaces: "Lively / Wallpaper Engine packs",
        contents: "manifest.toml, shader.wgsl / video / depth-map, auto-UI schema",
        snippet: r#"kind = "wall"
id = "core.aurora-mesh"
name = "Aurora Mesh"
entry = "shader.wgsl"
capabilities = ["audio_fft"]

[[settings]]
type = "slider"
key = "speed"
label = "Flow Speed"
min = 0.2
max = 3.0
default = 1.0"#,
    },
    Specimen {
        ext: ".pgtheme",
        role: "Global Design Tokens",
        prog_id: "mayank.parget.pgtheme",
        replaces: ".theme.toml / CSS skins",
        contents: "manifest.toml, palette, Mica/Acrylic materials, spring curves",
        snippet: r##"name = "Obsidian Plaster"
bg_hex = "#0E1014"
surface_hex = "#171B23"
accent_hex = "#52B6E8"
material = "acrylic"
corner_radius = 14.0
spring_stiffness = 340.0
spring_damping = 26.0"##,
    },
    Specimen {
        ext: ".pgplug",
        role: "Sandboxed Native Plugin",
        prog_id: "mayank.parget.pgplug",
        replaces: "DLL / WebView extensions",
        contents: "manifest.toml, compiled .wasm or .rhai script, declared capabilities",
        snippet: r#"kind = "plug"
id = "core.focus-companion"
name = "Focus Companion"
entry = "plugin.rhai"
capabilities = ["read_sensors"]

# Fuel-metered wasmi WASM or capped Rhai.
# Zero WebView. Zero unchecked network access."#,
    },
    Specimen {
        ext: ".pgpack",
        role: "All-in-One Suite Preset",
        prog_id: "mayank.parget.pgpack",
        replaces: "Full manual desktop backups",
        contents: "manifest.toml, preset.toml bundling theme + wall + skin + dock layout",
        snippet: r#"kind = "pack"
id = "core.creator-desk"
name = "Creator Desk Preset"
entry = "preset.toml"
tags = ["bundle", "desk", "preset"]
# Double-click in Windows Explorer to preview
# permissions and install in one click."#,
    },
];
