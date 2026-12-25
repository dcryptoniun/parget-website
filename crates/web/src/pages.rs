use crate::components::{DesktopStage, copy_to_clipboard};
use crate::data::{SPECIMENS, load_embedded_site_data};
use leptos::prelude::*;
use leptos_router::components::A;

#[component]
pub fn HomePage() -> impl IntoView {
    let (active_spec, set_active_spec) = signal(0usize);
    let data = load_embedded_site_data();

    view! {
        <main>
            <section class="hero">
                <div class="container">
                    <div class="hero-head">
                        <div>
                            <p class="hero-kicker">"Windows 11 Desktop Suite · Pure Rust"</p>
                            <h1 class="hero-title">"Sculpt your Windows desktop."</h1>
                        </div>
                        <div class="hero-aside">
                            <p class="hero-lead">
                                "One native, GPU-accelerated engine replacing Rainmeter, Lively Wallpaper, TranslucentTB, docks, and Dynamic Island apps — without replacing explorer.exe or loading a single WebView."
                            </p>
                            <div class="hero-cta-row">
                                <A href="/download" attr:class="btn btn-primary">
                                    {format!("Download {}", data.tag)}
                                </A>
                                <A href="/packages" attr:class="btn">"Explore .pg* Format"</A>
                            </div>
                            <div class="hero-meta-strip">
                                <span>"Zero WebView"</span>
                                <span>"x64 & ARM64"</span>
                                <span>"MIT / Apache-2.0"</span>
                                <span>"com.mayank.parget"</span>
                            </div>
                        </div>
                    </div>

                    <DesktopStage />
                </div>
            </section>

            <section class="section">
                <div class="container">
                    <div class="section-head">
                        <div>
                            <div class="section-index">"01 / Five Surfaces, One Engine"</div>
                            <h2 class="section-title">"Replace five scattered utilities with one quiet runtime."</h2>
                        </div>
                        <p class="section-desc">
                            "Every module shares a single spring physics clock, one sensor/FFT bus, and one idle-sleep frame pacer — so your desktop moves at 120Hz when active and rests at 0% GPU when settled."
                        </p>
                    </div>

                    <div class="spec-grid">
                        <div class="spec-cell">
                            <span class="spec-num">"A"</span>
                            <h3>"Desktop Widgets"</h3>
                            <p>"Measures for CPU, RAM, GPU, disk, network, WASAPI audio FFT, GSMTC media, and math formulas — rendered as native arcs, bars, histograms, and text with magnetic Widget Studio."</p>
                            <div class="spec-replaces">"Replaces Rainmeter · .pgskin"</div>
                        </div>
                        <div class="spec-cell">
                            <span class="spec-num">"B"</span>
                            <h3>"Live Wallpapers"</h3>
                            <p>"WGSL shaders, video metadata pipelines, 2.5D depth parallax, multi-monitor span/duplicate, Windows 11 24H2 Progman parenting, smart pause rules, and automatic CPU fallback."</p>
                            <div class="spec-replaces">"Replaces Lively Wallpaper · .pgwall"</div>
                        </div>
                        <div class="spec-cell">
                            <span class="spec-num">"C"</span>
                            <h3>"Live Island"</h3>
                            <p>"Morphing top notch with OLED burn-in auto-hide, thin-line maximized state, media controls, volume/brightness HUD, clipboard history, File Shelf, Pomodoro, and quick notes."</p>
                            <div class="spec-replaces">"Replaces Dynamic Island clones"</div>
                        </div>
                        <div class="spec-cell">
                            <span class="spec-num">"D"</span>
                            <h3>"Glass Dock & Top Bar"</h3>
                            <p>"Floating cosine-magnified dock, modern taskbar, or YASB-style top bar with TranslucentTB context materials and GlazeWM / Komorebi workspace IPC parsers."</p>
                            <div class="spec-replaces">"Replaces TranslucentTB & MyDockFinder"</div>
                        </div>
                        <div class="spec-cell">
                            <span class="spec-num">"E"</span>
                            <h3>"Safe Lockscreen & .scr"</h3>
                            <p>"Zero LogonUI injection. Generates native dynamic lockscreen PNG wallpapers via WinRT plus a standalone parget-saver.scr ambient screen with optional wake-lock handoff."</p>
                            <div class="spec-replaces">"Safe two-tier Windows 11 design"</div>
                        </div>
                        <div class="spec-cell">
                            <span class="spec-num">"F"</span>
                            <h3>"Sandboxed Plugins"</h3>
                            <p>"Authors ship fuel-metered WebAssembly (wasmi) or capped Rhai scripts inside .pgplug bundles, emitting native declarative UI trees gated by explicit capabilities."</p>
                            <div class="spec-replaces">"No DLL injection · .pgplug"</div>
                        </div>
                    </div>
                </div>
            </section>

            <section class="section">
                <div class="container split-feature">
                    <div class="art-frame">
                        <img src="/media/plaster-relief.jpg" alt="Sculpted dark mineral plaster relief inspired by architectural pargeting" decoding="async" />
                    </div>
                    <div>
                        <div class="section-index">"02 / Craft & Safety"</div>
                        <h2 class="section-title">"Engineered like architecture, not an overlay hack."</h2>
                        <p class="section-desc" style="margin-top:1.1rem;">
                            "All unsafe Win32 and WinRT FFI lives inside a single crate (win-bridge). The other 12 crates enforce #![forbid(unsafe_code)]. Every taskbar hide operation is locked inside an RAII TaskbarGuard drop guard — plus global panic hotkey Ctrl+Alt+Shift+R and Shift-on-launch Safe Mode."
                        </p>
                        <div class="stat-pair">
                            <div>
                                <div class="stat-big">"12 / 13"</div>
                                <div class="stat-cap">"Crates with #![forbid(unsafe_code)]"</div>
                            </div>
                            <div>
                                <div class="stat-big">"0 MB"</div>
                                <div class="stat-cap">"Embedded Chromium / WebView2"</div>
                            </div>
                        </div>
                    </div>
                </div>
            </section>

            <section class="section">
                <div class="container">
                    <div class="section-head">
                        <div>
                            <div class="section-index">"03 / The .pg* Container Family"</div>
                            <h2 class="section-title">"One double-click format for the entire community."</h2>
                        </div>
                        <p class="section-desc">
                            "Every package is a validated ZIP archive with a TOML manifest, traversal & size guards, and explicit capability declarations registered under mayank.parget.*."
                        </p>
                    </div>

                    <div class="specimen-layout">
                        <div class="specimen-tabs" role="tablist">
                            {SPECIMENS.iter().enumerate().map(|(idx, s)| {
                                let cls = move || if active_spec.get() == idx { "specimen-tab active" } else { "specimen-tab" };
                                view! {
                                    <button
                                        type="button"
                                        role="tab"
                                        class=cls
                                        on:click=move |_| set_active_spec.set(idx)
                                    >
                                        <span class="specimen-ext">{s.ext}</span>
                                        <span class="specimen-role">{s.role}</span>
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                        <div class="specimen-body">
                            {move || {
                                let s = SPECIMENS[active_spec.get()];
                                view! {
                                    <div>
                                        <h3 style="font-family:var(--font-display);font-size:1.75rem;margin:0 0 0.4rem;letter-spacing:-0.03em;">
                                            {format!("{} — {}", s.ext, s.role)}
                                        </h3>
                                        <p style="margin:0;color:var(--ink-muted);">{s.contents}</p>
                                    </div>
                                    <div class="specimen-meta">
                                        <span>"ProgID: "<strong>{s.prog_id}</strong></span>
                                        <span>"Equivalent: "<strong>{s.replaces}</strong></span>
                                    </div>
                                    <pre class="code-block"><code>{s.snippet}</code></pre>
                                }
                            }}
                        </div>
                    </div>
                </div>
            </section>

            <section class="section">
                <div class="container split-feature reverse">
                    <div>
                        <div class="section-index">"04 / Ambient Lockscreen"</div>
                        <h2 class="section-title">"Quiet at idle. Instant on wake."</h2>
                        <p class="section-desc" style="margin-top:1.1rem;">
                            "Windows protects LogonUI.exe on an isolated secure desktop. Rather than risky injection, Parget updates your real lockscreen wallpaper via WinRT and ships parget-saver.scr for 120Hz ambient clocks and media controls with optional LockWorkStation() handoff."
                        </p>
                        <div class="hero-cta-row" style="margin-top:1.75rem;">
                            <A href="/download" attr:class="btn btn-primary">"Get v0.3.0 for Windows"</A>
                            <A href="/docs" attr:class="btn">"Read the Docs"</A>
                        </div>
                    </div>
                    <div class="art-frame wide">
                        <img src="/media/dusk-monolith.jpg" alt="Calm dark basalt twilight monolith landscape for Parget ambient lockscreen" decoding="async" />
                    </div>
                </div>
            </section>

            <section class="section">
                <div class="container">
                    <div class="section-head">
                        <div>
                            <div class="section-index">"05 / Tradeoffs & Parity"</div>
                            <h2 class="section-title">"Built without the usual desktop-mod compromises."</h2>
                        </div>
                    </div>
                    <div class="table-wrap">
                        <table class="cmp">
                            <thead>
                                <tr>
                                    <th>"Capability"</th>
                                    <th class="parget-col">"Parget"</th>
                                    <th>"Rainmeter"</th>
                                    <th>"Lively"</th>
                                    <th>"Seelen UI"</th>
                                    <th>"Windhawk"</th>
                                </tr>
                            </thead>
                            <tbody>
                                <tr>
                                    <td>"Zero WebView / Electron"</td>
                                    <td class="yes parget-col">"Yes (Rust)"</td>
                                    <td class="yes">"Yes"</td>
                                    <td class="no">"WebView2"</td>
                                    <td class="no">"WebView2"</td>
                                    <td class="yes">"Yes"</td>
                                </tr>
                                <tr>
                                    <td>"Zero DLL injection"</td>
                                    <td class="yes parget-col">"Yes"</td>
                                    <td class="yes">"Yes"</td>
                                    <td class="yes">"Yes"</td>
                                    <td class="yes">"Yes"</td>
                                    <td class="no">"Hooks"</td>
                                </tr>
                                <tr>
                                    <td>"RAII Taskbar crash guard"</td>
                                    <td class="yes parget-col">"Yes + Hotkey"</td>
                                    <td class="no">"—"</td>
                                    <td class="no">"—"</td>
                                    <td class="no">"Manual"</td>
                                    <td class="no">"—"</td>
                                </tr>
                                <tr>
                                    <td>"WGSL + WASM/Rhai sandbox"</td>
                                    <td class="yes parget-col">"Yes (.pg*)"</td>
                                    <td class="no">"INI / DLL"</td>
                                    <td class="no">"Web JS"</td>
                                    <td class="no">"—"</td>
                                    <td class="no">"C++ mods"</td>
                                </tr>
                                <tr>
                                    <td>"Widgets + Wall + Dock + Island"</td>
                                    <td class="yes parget-col">"All 4"</td>
                                    <td class="no">"Widgets"</td>
                                    <td class="no">"Wallpaper"</td>
                                    <td class="no">"Shell UI"</td>
                                    <td class="no">"Patches"</td>
                                </tr>
                            </tbody>
                        </table>
                    </div>
                </div>
            </section>
        </main>
    }
}

#[component]
pub fn PackagesPage() -> impl IntoView {
    let data = load_embedded_site_data();
    let (query, set_query) = signal(String::new());
    let (kind_filter, set_kind_filter) = signal("all");
    let (copied_id, set_copied_id) = signal(Option::<String>::None);

    let all_packages = data.packages;
    let filtered = move || {
        let q = query.get().trim().to_ascii_lowercase();
        let k = kind_filter.get();
        all_packages
            .iter()
            .filter(|p| {
                if k != "all" && p.kind != k {
                    return false;
                }
                if q.is_empty() {
                    return true;
                }
                p.name.to_ascii_lowercase().contains(&q)
                    || p.description.to_ascii_lowercase().contains(&q)
                    || p.id.to_ascii_lowercase().contains(&q)
                    || p.tags.iter().any(|t| t.to_ascii_lowercase().contains(&q))
            })
            .cloned()
            .collect::<Vec<_>>()
    };

    let kinds = ["all", "pgskin", "pgwall", "pgtheme", "pgplug", "pgpack"];

    view! {
        <main>
            <div class="page-hero">
                <div class="container">
                    <div class="section-index">"Community Registry · Starter Index"</div>
                    <h1>"Packages & .pg* Extensions"</h1>
                    <p>"Validated, capability-declared bundles ready to inspect, install, and share with the Parget CLI or native Control Hub."</p>
                </div>
            </div>

            <div class="container" style="padding-bottom:5rem;">
                <div class="filter-bar">
                    <input
                        type="search"
                        id="pkg-search"
                        class="search-input"
                        placeholder="Search skins, shaders, themes, plugins..."
                        on:input=move |ev| set_query.set(event_target_value(&ev))
                    />
                    <div class="seg-group">
                        {kinds.into_iter().map(|k| {
                            let label = if k == "all" { "All".to_string() } else { format!(".{k}") };
                            let cls = move || if kind_filter.get() == k { "seg-btn active" } else { "seg-btn" };
                            view! {
                                <button type="button" class=cls on:click=move |_| set_kind_filter.set(k)>
                                    {label}
                                </button>
                            }
                        }).collect_view()}
                    </div>
                </div>

                <div class="pkg-grid">
                    {move || filtered().into_iter().map(|p| {
                        let cmd = format!("parget install {}.{}", p.id, p.kind);
                        let cmd_copy = cmd.clone();
                        let pid = p.id.clone();
                        let pid_check = p.id.clone();
                        let caps = if p.capabilities.is_empty() {
                            "No permissions requested".to_string()
                        } else {
                            p.capabilities.join(", ")
                        };
                        view! {
                            <article class="pkg-card">
                                <div class="pkg-head">
                                    <span class="pkg-ext-tag">{format!(".{}", p.kind)}</span>
                                    <span class="mono" style="font-size:0.72rem;color:var(--ink-subtle);">
                                        {if p.verified { format!("v{} · verified", p.version) } else { format!("v{}", p.version) }}
                                    </span>
                                </div>
                                <h3>{p.name}</h3>
                                <p>{p.description}</p>
                                <div class="mono" style="font-size:0.7rem;color:var(--ink-subtle);">
                                    {format!("by {} · Permissions: {caps}", p.author)}
                                </div>
                                <div class="cmd-line">
                                    <code>{cmd}</code>
                                    <button
                                        type="button"
                                        class="seg-btn"
                                        on:click=move |_| {
                                            copy_to_clipboard(cmd_copy.clone());
                                            set_copied_id.set(Some(pid.clone()));
                                        }
                                    >
                                        {move || if copied_id.get().as_deref() == Some(pid_check.as_str()) { "Copied" } else { "Copy" }}
                                    </button>
                                </div>
                            </article>
                        }
                    }).collect_view()}
                </div>
            </div>
        </main>
    }
}

#[component]
pub fn DownloadPage() -> impl IntoView {
    let data = load_embedded_site_data();
    view! {
        <main>
            <div class="page-hero">
                <div class="container">
                    <div class="section-index">{format!("Release {} · Windows 10/11", data.tag)}</div>
                    <h1>"Download Parget"</h1>
                    <p>"Native LTO-optimized builds for Windows x64 and ARM64. Verify integrity with the published SHA256SUMS files on every release."</p>
                    <div class="hero-cta-row" style="margin-top:1.5rem;">
                        <a class="btn btn-primary" href=data.release_url.clone() target="_blank" rel="noopener noreferrer">
                            {format!("Open GitHub Release {}", data.tag)}
                        </a>
                        <a class="btn" href="https://github.com/dcryptoniun/parget/releases" target="_blank" rel="noopener noreferrer">
                            "All Releases"
                        </a>
                    </div>
                </div>
            </div>

            <div class="container" style="padding:2rem 0 5rem;">
                <div class="dl-grid">
                    {data.assets.into_iter().map(|a| {
                        view! {
                            <article class="dl-card">
                                <div class="pkg-head">
                                    <span class="pkg-ext-tag">{a.arch}</span>
                                    <span class="mono" style="font-size:0.72rem;color:var(--ink-subtle);">{a.kind}</span>
                                </div>
                                <h3>{a.name}</h3>
                                <p style="margin:0;color:var(--ink-muted);font-size:0.92rem;flex:1;">{a.description}</p>
                                <a class="btn" href=a.url target="_blank" rel="noopener noreferrer">"Download"</a>
                            </article>
                        }
                    }).collect_view()}
                </div>

                <div style="margin-top:2.5rem;">
                    <h2 style="font-family:var(--font-display);font-size:1.5rem;margin-bottom:0.8rem;">"Verify SHA-256 (PowerShell)"</h2>
                    <pre class="code-block"><code>"Get-FileHash .\\Parget-Portable-x64.zip -Algorithm SHA256"</code></pre>
                </div>

                <div style="margin-top:2rem;">
                    <p style="color:var(--ink-muted);font-size:0.9rem;">
                        "Package identity: "<code>{data.package_id}</code>" · MSIX identity: "<code>{data.msix_identity}</code>" · Note: Winget and automated CI code-signing are intentionally not enabled in this release."
                    </p>
                </div>
            </div>
        </main>
    }
}

#[component]
pub fn DocsPage() -> impl IntoView {
    view! {
        <main>
            <div class="page-hero">
                <div class="container">
                    <div class="section-index">"Documentation"</div>
                    <h1>"Built to be read, audited, and extended."</h1>
                    <p>"Everything you need to run Parget safely, automate it from scripts, and author .pg* bundles."</p>
                </div>
            </div>

            <div class="container docs-layout">
                <nav class="docs-nav" aria-label="Docs sections">
                    <a href="#quickstart">"Quick Start"</a>
                    <a href="#cli">"CLI Reference"</a>
                    <a href="#safety">"Safety & Recovery"</a>
                    <a href="#authoring">"Authoring .pg* Packs"</a>
                    <a href="#architecture">"Workspace Architecture"</a>
                </nav>

                <article class="docs-article">
                    <section id="quickstart">
                        <h2>"Quick Start"</h2>
                        <p>"Unzip Parget-Portable-x64.zip (or arm64) and launch parget-hub.exe. Hold Shift while launching to enter Safe Mode (pauses dock hiding, plugins, and autostart wallpapers)."</p>
                        <pre class="code-block"><code>"parget status\nparget samples generate .\\samples\nparget package validate .\\samples\\aurora-mesh.pgwall"</code></pre>
                    </section>

                    <section id="cli">
                        <h2>"CLI Reference"</h2>
                        <pre class="code-block"><code>"parget wallpaper set aurora.pgwall --monitor 1
parget wallpaper pause
parget profile load gaming
parget install my-skin.pgskin
parget plugin run focus-companion.pgplug --grant-sensors
parget lockscreen render lock.png
parget panic-restore
parget diag"</code></pre>
                    </section>

                    <section id="safety">
                        <h2>"Safety & Crash Recovery"</h2>
                        <p>"Every operation that hides Shell_TrayWnd or Shell_SecondaryTrayWnd holds an RAII win_bridge::TaskbarGuard drop guard. Normal exit, errors, and panics automatically restore the stock Windows taskbar."</p>
                        <p>"Global panic hotkey: "<code>"Ctrl+Alt+Shift+R"</code>" restores the taskbar immediately from anywhere."</p>
                    </section>

                    <section id="authoring">
                        <h2>"Authoring .pg* Packages"</h2>
                        <p>"Packages are standard Deflate ZIP archives containing a root manifest.toml plus entry assets. Parget validates archive paths against traversal, enforces a 1,024-entry and 256 MiB limit, and shows requested capabilities before extraction."</p>
                        <p>"File association ProgIDs use "<code>"mayank.parget.pgskin"</code>", "<code>"mayank.parget.pgwall"</code>", "<code>"mayank.parget.pgtheme"</code>", "<code>"mayank.parget.pgplug"</code>", and "<code>"mayank.parget.pgpack"</code>"."</p>
                    </section>

                    <section id="architecture">
                        <h2>"Workspace Architecture"</h2>
                        <pre class="code-block"><code>"crates/
  parget-core/          Config, profiles, IPC, .pg* engine, Fluent i18n, Ed25519 updater
  win-bridge/           Isolated unsafe Win32/WinRT FFI + TaskbarGuard
  anim-engine/          Damped springs, easing, FramePacer (0% GPU idle sleep)
  data-engine/          sysinfo sensors, rustfft spectrum, GSMTC, expr, GlazeWM/Komorebi
  plugin-host/          Fuel-metered wasmi WASM & capped Rhai sandbox
  module-island/        Dynamic Island state machine & 7 modules
  module-dock/          Glass Dock, Taskbar, Top Bar, TranslucentTB states
  module-widgets/       Meters, Widget Studio snap-to-grid, .pgskin import/export
  module-lockscreen/    WinRT lockscreen PNG compositor + .scr mode logic
  ui-hub/               eframe/egui Control Hub, Installer, Command Palette
  worker-wallpaper/     wgpu shader engine, smart pause, CPU fallback
  worker-screensaver/   parget-saver.scr (/s, /c, /p)
  parget-cli/           Automation CLI"</code></pre>
                    </section>
                </article>
            </div>
        </main>
    }
}

#[component]
pub fn ChangelogPage() -> impl IntoView {
    view! {
        <main>
            <div class="page-hero">
                <div class="container">
                    <div class="section-index">"Changelog"</div>
                    <h1>"Release History"</h1>
                    <p>"Every version bump in Cargo.toml automatically builds Windows x64 & ARM64 artifacts and publishes a GitHub Release."</p>
                </div>
            </div>

            <div class="container" style="padding:3rem 0 5rem;max-width:780px;display:grid;gap:1.5rem;">
                <article class="dl-card">
                    <div class="pkg-head">
                        <span class="pkg-ext-tag">"v0.3.0"</span>
                        <span class="mono" style="font-size:0.74rem;color:var(--ink-subtle);">"2026-12-25"</span>
                    </div>
                    <h3>"Unsigned Setup Installers (EXE + MSI) & Native Format Converter"</h3>
                    <ul style="color:var(--ink-muted);margin:0;padding-left:1.25rem;line-height:1.75;">
                        <li>"Added unsigned per-user Inno Setup 6 EXE (Parget-Setup-x64.exe / arm64.exe) and WiX v4 MSI (Parget-Setup-x64.msi / arm64.msi) installers."</li>
                        <li>"Includes Start Menu shortcut, Desktop shortcut, Windows sign-in autostart (--minimized), clean uninstall, and all 5 mayank.parget.* .pg* file associations."</li>
                        <li>"Added HKCU Run registry startup toggle inside Parget Settings."</li>
                        <li>"External formats (.ini / .rmskin) now convert strictly into native .pgskin bundles via `parget convert` and Widget Studio before installing."</li>
                    </ul>
                </article>
                <article class="dl-card">
                    <div class="pkg-head">
                        <span class="pkg-ext-tag">"v0.2.0"</span>
                        <span class="mono" style="font-size:0.74rem;color:var(--ink-subtle);">"2026-12-25"</span>
                    </div>
                    <h3>"Rival-Parity Feature Complete Release"</h3>
                    <ul style="color:var(--ink-muted);margin:0;padding-left:1.25rem;line-height:1.75;">
                        <li>"Live authenticated loopback IPC daemon + Control Hub integration controlling wallpapers, profiles, palette, and taskbar restore live."</li>
                        <li>"Rainmeter .ini & .rmskin ZIP archive importer with path-traversal and ZIP-bomb guards, plus Widget Studio undo/redo, inspector panel, and real ArcGauge/Histogram rendering."</li>
                        <li>"5 built-in WGSL live wallpaper shaders with polished CPU previews (Aurora Mesh, Basalt Waves, Liquid Glass Orbs, Audio Horizon FFT, Monolith Starfield), 2.5D depth parallax, slideshow transitions, and per-monitor smart pause manager."</li>
                        <li>"TranslucentTB-class SetWindowCompositionAttribute taskbar accent control, Dock auto-hide edge reveal + pin/unpin/reorder, YASB Top Bar slot layout, and ShellExecuteW / TaskbarCreated Win32 hooks."</li>
                        <li>"Island multi-note scratchpad, clipboard search & pinning, Volume/Brightness/Mic/Bluetooth HUD triggers, and lockscreen crisp bitmap typography renderer."</li>
                        <li>"Sandboxed Rhai KV state store + interactive UI button action dispatch, fuzzy Flow-Launcher-class Command Palette (conversions + web bangs), and one-file .pgpack suite backup/restore."</li>
                    </ul>
                </article>
                <article class="dl-card">
                    <div class="pkg-head">
                        <span class="pkg-ext-tag">"v0.1.0"</span>
                        <span class="mono" style="font-size:0.74rem;color:var(--ink-subtle);">"2026-12-25"</span>
                    </div>
                    <h3>"Initial Native Rust Suite Release"</h3>
                    <ul style="color:var(--ink-muted);margin:0;padding-left:1.25rem;line-height:1.75;">
                        <li>"13-crate modular Rust workspace with #![forbid(unsafe_code)] everywhere outside win-bridge."</li>
                        <li>"Live Island, Glass Dock / Modern Taskbar / Top Bar, Widget Studio, Live Wallpaper worker, and parget-saver.scr."</li>
                        <li>"Full .pgskin, .pgwall, .pgtheme, .pgplug, and .pgpack ZIP container ecosystem under mayank.parget.*."</li>
                        <li>"Sandboxed wasmi WebAssembly and Rhai plugin runtime with explicit capability grants."</li>
                        <li>"Mozilla Fluent localization (en-US, hi-IN, and RTL ar)."</li>
                        <li>"Ed25519 + SHA-256 runtime update-manifest verifier and automatic boot rollback tracker."</li>
                    </ul>
                </article>
            </div>
        </main>
    }
}
