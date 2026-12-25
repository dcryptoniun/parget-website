use leptos::prelude::*;
use leptos_router::components::A;

fn set_html_attr(attr: &str, value: &str, storage_key: &str) {
    if let Some(window) = web_sys::window() {
        if let Some(doc) = window.document() {
            if let Some(el) = doc.document_element() {
                let _ = el.set_attribute(attr, value);
            }
        }
        if let Ok(Some(storage)) = window.local_storage() {
            let _ = storage.set_item(storage_key, value);
        }
    }
}

fn read_storage(key: &str, fallback: &str) -> String {
    web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item(key).ok().flatten())
        .unwrap_or_else(|| fallback.to_string())
}

pub fn copy_to_clipboard(text: String) {
    if let Some(window) = web_sys::window() {
        let clip = window.navigator().clipboard();
        let _ = clip.write_text(&text);
    }
}

#[component]
pub fn SiteHeader() -> impl IntoView {
    view! {
        <header class="site-header">
            <div class="container nav-inner">
                <A href="/" attr:class="brand">
                    <img src="/parget.svg" alt="Parget logo" width="28" height="28" />
                    <span>"Parget"</span>
                    <span class="brand-sub">"mayank.parget"</span>
                </A>

                <nav class="nav-links" aria-label="Primary navigation">
                    <A href="/" attr:class="nav-link">"Overview"</A>
                    <A href="/packages" attr:class="nav-link">"Packages"</A>
                    <A href="/docs" attr:class="nav-link">"Docs"</A>
                    <A href="/changelog" attr:class="nav-link">"Changelog"</A>
                </nav>

                <div class="nav-actions">
                    <a
                        class="btn btn-sm"
                        href="https://github.com/dcryptoniun/parget"
                        target="_blank"
                        rel="noopener noreferrer"
                    >
                        "GitHub"
                    </a>
                    <A href="/download" attr:class="btn btn-primary btn-sm">"Download"</A>
                </div>
            </div>
        </header>
    }
}

#[component]
pub fn SiteFooter() -> impl IntoView {
    view! {
        <footer class="site-footer">
            <div class="container footer-grid">
                <div>
                    <div class="brand" style="margin-bottom: 0.75rem;">
                        <img src="/parget.svg" alt="Parget" width="26" height="26" />
                        <span>"Parget"</span>
                    </div>
                    <p style="margin: 0; max-width: 34ch;">
                        "Sculpt your Windows desktop. 100% Native Rust, zero WebView, dual-licensed MIT / Apache-2.0."
                    </p>
                    <p class="mono" style="margin: 0.9rem 0 0; font-size: 0.72rem; color: var(--ink-subtle);">
                        "com.mayank.parget · MSIX: mayank.parget · Built with Leptos + WASM"
                    </p>
                </div>
                <div class="footer-col">
                    <h4>"Suite"</h4>
                    <A href="/">"Overview"</A>
                    <A href="/packages">".pg* Packages"</A>
                    <A href="/download">"Download"</A>
                    <A href="/changelog">"Changelog"</A>
                </div>
                <div class="footer-col">
                    <h4>"Reference"</h4>
                    <A href="/docs#cli">"CLI Automation"</A>
                    <A href="/docs#safety">"TaskbarGuard & Safe Mode"</A>
                    <A href="/docs#authoring">"Package Spec"</A>
                    <A href="/docs#architecture">"Crate Workspace"</A>
                </div>
                <div class="footer-col">
                    <h4>"Project"</h4>
                    <a href="https://github.com/dcryptoniun/parget" target="_blank" rel="noopener noreferrer">"Source on GitHub"</a>
                    <a href="https://github.com/dcryptoniun/parget/releases" target="_blank" rel="noopener noreferrer">"Releases"</a>
                    <a href="https://github.com/dcryptoniun/parget/issues" target="_blank" rel="noopener noreferrer">"Issues"</a>
                    <span style="display:block;padding:0.25rem 0;color:var(--ink-subtle);">"GerStudio · Mayank Meena"</span>
                </div>
            </div>
        </footer>
    }
}

/// Floating tactile "Sculpt This Page" dock allowing visitors to live-customize
/// the website itself — theme palette, corner relief radius, and surface material.
#[component]
pub fn SculptDock() -> impl IntoView {
    let (open, set_open) = signal(false);
    let (theme, set_theme) = signal(read_storage("parget-theme", "obsidian"));
    let (radius, set_radius) = signal(read_storage("parget-radius", "arch"));
    let (material, set_material) = signal(read_storage("parget-material", "frosted"));

    let pick_theme = move |val: &'static str| {
        set_theme.set(val.to_string());
        set_html_attr("data-theme", val, "parget-theme");
    };
    let pick_radius = move |val: &'static str| {
        set_radius.set(val.to_string());
        set_html_attr("data-radius", val, "parget-radius");
    };
    let pick_material = move |val: &'static str| {
        set_material.set(val.to_string());
        set_html_attr("data-material", val, "parget-material");
    };

    view! {
        <aside class="sculpt-dock" aria-label="Live page customization">
            <Show when=move || open.get()>
                <div class="sculpt-panel">
                    <div class="sculpt-row">
                        <span class="sculpt-label">"Surface Theme"</span>
                        <div class="sculpt-swatches">
                            <button
                                type="button"
                                class=move || if theme.get() == "obsidian" { "swatch-btn active" } else { "swatch-btn" }
                                on:click=move |_| pick_theme("obsidian")
                            >
                                <span class="swatch-dot" style="background:#0E1014;"></span>
                                "Obsidian"
                            </button>
                            <button
                                type="button"
                                class=move || if theme.get() == "alabaster" { "swatch-btn active" } else { "swatch-btn" }
                                on:click=move |_| pick_theme("alabaster")
                            >
                                <span class="swatch-dot" style="background:#F3EFE6;"></span>
                                "Plaster"
                            </button>
                            <button
                                type="button"
                                class=move || if theme.get() == "oled" { "swatch-btn active" } else { "swatch-btn" }
                                on:click=move |_| pick_theme("oled")
                            >
                                <span class="swatch-dot" style="background:#000000;"></span>
                                "OLED"
                            </button>
                            <button
                                type="button"
                                class=move || if theme.get() == "cedar" { "swatch-btn active" } else { "swatch-btn" }
                                on:click=move |_| pick_theme("cedar")
                            >
                                <span class="swatch-dot" style="background:#E19A5D;"></span>
                                "Cedar"
                            </button>
                        </div>
                    </div>

                    <div class="sculpt-row">
                        <span class="sculpt-label">"Corner Relief"</span>
                        <div class="seg-group" style="width:100%;justify-content:space-between;">
                            <button
                                type="button"
                                class=move || if radius.get() == "sharp" { "seg-btn active" } else { "seg-btn" }
                                on:click=move |_| pick_radius("sharp")
                            >"Sharp"</button>
                            <button
                                type="button"
                                class=move || if radius.get() == "arch" { "seg-btn active" } else { "seg-btn" }
                                on:click=move |_| pick_radius("arch")
                            >"Arch"</button>
                            <button
                                type="button"
                                class=move || if radius.get() == "pill" { "seg-btn active" } else { "seg-btn" }
                                on:click=move |_| pick_radius("pill")
                            >"Soft"</button>
                        </div>
                    </div>

                    <div class="sculpt-row">
                        <span class="sculpt-label">"Material"</span>
                        <div class="seg-group" style="width:100%;justify-content:space-between;">
                            <button
                                type="button"
                                class=move || if material.get() == "flat" { "seg-btn active" } else { "seg-btn" }
                                on:click=move |_| pick_material("flat")
                            >"Flat"</button>
                            <button
                                type="button"
                                class=move || if material.get() == "frosted" { "seg-btn active" } else { "seg-btn" }
                                on:click=move |_| pick_material("frosted")
                            >"Frosted"</button>
                            <button
                                type="button"
                                class=move || if material.get() == "mica" { "seg-btn active" } else { "seg-btn" }
                                on:click=move |_| pick_material("mica")
                            >"Mica"</button>
                        </div>
                    </div>
                </div>
            </Show>

            <button
                type="button"
                id="sculpt-toggle"
                class="sculpt-trigger"
                on:click=move |_| set_open.update(|v| *v = !*v)
            >
                <span style="width:9px;height:9px;border-radius:99px;background:var(--accent);"></span>
                <span>{move || if open.get() { "Close Sculptor" } else { "Sculpt this page" }}</span>
            </button>
        </aside>
    }
}

/// Interactive desktop preview stage powered directly by Leptos reactive signals.
#[component]
pub fn DesktopStage() -> impl IntoView {
    let (profile, set_profile) = signal("work");
    let (island_state, set_island_state) = signal("compact");
    let (dock_mode, set_dock_mode) = signal("dock");
    let (playing, set_playing) = signal(true);
    let (hover_idx, set_hover_idx) = signal(Option::<usize>::None);
    let (wall_idx, set_wall_idx) = signal(0usize);

    let bg_style = move || {
        let img = match (profile.get(), wall_idx.get()) {
            ("oled", _) => "/media/dusk-monolith.jpg",
            (_, 1) => "/media/aurora-preview.png",
            (_, 2) => "/media/plaster-relief.jpg",
            _ => "/media/hero-surface.jpg",
        };
        format!("background-image: url('{img}');")
    };

    let pause_active = move || profile.get() == "gaming" || profile.get() == "battery";
    let cpu_pct = move || match profile.get() {
        "gaming" => 68,
        "battery" => 12,
        "oled" => 9,
        _ => 18,
    };
    let ram_pct = move || match profile.get() {
        "gaming" => 74,
        "battery" => 36,
        _ => 42,
    };

    let dock_apps = ["FS", "WT", "ED", "VS", "MU", "ST"];
    let dock_labels = [
        "Explorer", "Terminal", "Browser", "Editor", "Music", "Settings",
    ];

    let icon_scale = move |idx: usize| -> String {
        let Some(h) = hover_idx.get() else {
            return "transform: scale(1);".to_string();
        };
        let dist = (idx as f32 - h as f32).abs();
        let scale = if dist >= 2.2 {
            1.0
        } else {
            let falloff = 0.5 * (1.0 + (std::f32::consts::PI * dist / 2.2).cos());
            1.0 + 0.42 * falloff
        };
        format!("transform: scale({scale:.3});")
    };

    let cycle_island = move |_| {
        let next = match island_state.get() {
            "compact" => "expanded",
            "expanded" => "thin",
            "thin" => "hidden",
            _ => "compact",
        };
        set_island_state.set(next);
    };

    let apply_profile = move |id: &'static str| {
        set_profile.set(id);
        match id {
            "gaming" => set_island_state.set("thin"),
            "oled" => set_island_state.set("hidden"),
            "battery" => set_island_state.set("hidden"),
            _ => set_island_state.set("compact"),
        }
    };

    let canvas_class = move || {
        if pause_active() {
            "desktop-canvas paused-overlay"
        } else {
            "desktop-canvas"
        }
    };

    let dock_class = move || {
        let mut c = String::from("sim-dock");
        if profile.get() == "gaming" || profile.get() == "battery" {
            c.push_str(" solid");
        }
        if dock_mode.get() == "taskbar" {
            c.push_str(" taskbar");
        }
        c
    };

    let fft_heights = [14, 24, 38, 28, 42, 34, 22, 36, 44, 30, 18, 26, 32, 20];

    view! {
        <div class="stage-shell" id="live-stage">
            <div class="stage-toolbar">
                <div class="stage-label">"Interactive Desktop Preview · click Island, hover Dock, switch profiles"</div>
                <div style="display:flex;flex-wrap:wrap;gap:0.6rem;align-items:center;">
                    <div class="seg-group" aria-label="Profile switcher">
                        <button type="button" class=move || if profile.get() == "work" { "seg-btn active" } else { "seg-btn" } on:click=move |_| apply_profile("work")>"Work"</button>
                        <button type="button" class=move || if profile.get() == "gaming" { "seg-btn active" } else { "seg-btn" } on:click=move |_| apply_profile("gaming")>"Gaming"</button>
                        <button type="button" class=move || if profile.get() == "oled" { "seg-btn active" } else { "seg-btn" } on:click=move |_| apply_profile("oled")>"OLED Night"</button>
                        <button type="button" class=move || if profile.get() == "battery" { "seg-btn active" } else { "seg-btn" } on:click=move |_| apply_profile("battery")>"Battery"</button>
                    </div>
                    <div class="seg-group" aria-label="Bar mode">
                        <button type="button" class=move || if dock_mode.get() == "dock" { "seg-btn active" } else { "seg-btn" } on:click=move |_| set_dock_mode.set("dock")>"Dock"</button>
                        <button type="button" class=move || if dock_mode.get() == "taskbar" { "seg-btn active" } else { "seg-btn" } on:click=move |_| set_dock_mode.set("taskbar")>"Taskbar"</button>
                        <button type="button" class=move || if dock_mode.get() == "topbar" { "seg-btn active" } else { "seg-btn" } on:click=move |_| set_dock_mode.set("topbar")>"Top Bar"</button>
                    </div>
                    <button
                        type="button"
                        class="seg-btn"
                        style="border:1px solid var(--hairline);background:var(--bg);"
                        on:click=move |_| set_wall_idx.update(|i| *i = (*i + 1) % 3)
                    >
                        "Next Surface"
                    </button>
                </div>
            </div>

            <div class=canvas_class style=bg_style>
                <div>
                    <Show when=move || dock_mode.get() == "topbar">
                        <div class="sim-topbar">
                            <div class="sim-ws">
                                <span class="on">"1 Dev"</span>
                                <span>"2 Web"</span>
                                <span>"3 Design"</span>
                            </div>
                            <span>"GlazeWM / Komorebi Ready"</span>
                            <span>{move || format!("CPU {}% · 14:28", cpu_pct())}</span>
                        </div>
                    </Show>

                    <div class="island-wrap">
                        <div
                            class=move || format!("sim-island {}", island_state.get())
                            role="button"
                            tabindex="0"
                            title="Click to morph Live Island state"
                            on:click=cycle_island
                        >
                            <Show when=move || island_state.get() == "compact">
                                <div class="island-row">
                                    <div class="island-track">
                                        <span class="island-art"></span>
                                        <span class="island-title">"Midnight Plaster"</span>
                                    </div>
                                    <span class="mono" style="font-size:0.7rem;color:var(--accent);">
                                        {move || if playing.get() { "01:24" } else { "PAUSED" }}
                                    </span>
                                </div>
                            </Show>
                            <Show when=move || island_state.get() == "expanded">
                                <div class="island-row">
                                    <div class="island-track">
                                        <span class="island-art lg"></span>
                                        <div>
                                            <div class="island-title">"Midnight Plaster"</div>
                                            <div class="island-sub">"GerStudio · WinRT GSMTC"</div>
                                        </div>
                                    </div>
                                    <button
                                        type="button"
                                        class="island-btn"
                                        on:click=move |ev| {
                                            ev.stop_propagation();
                                            set_playing.update(|p| *p = !*p);
                                        }
                                    >
                                        {move || if playing.get() { "Pause" } else { "Play" }}
                                    </button>
                                </div>
                                <div class="island-controls">
                                    <span class="mono" style="font-size:0.68rem;">"01:24"</span>
                                    <div class="island-prog"><span style="width:42%;"></span></div>
                                    <span class="mono" style="font-size:0.68rem;">"03:34"</span>
                                </div>
                            </Show>
                        </div>
                    </div>

                    <div class="desktop-widgets">
                        <div class="w-card">
                            <div class="w-clock-time">"14:28"</div>
                            <div class="w-meta">"FRI · DEC 25 · SYSTEM PULSE"</div>
                            <div class="w-metric-row">
                                <span>"CPU"</span>
                                <span class="mono">{move || format!("{}%", cpu_pct())}</span>
                            </div>
                            <div class="w-bar"><span style=move || format!("width:{}%;", cpu_pct())></span></div>
                            <div class="w-metric-row">
                                <span>"RAM"</span>
                                <span class="mono">{move || format!("{}%", ram_pct())}</span>
                            </div>
                            <div class="w-bar"><span style=move || format!("width:{}%;", ram_pct())></span></div>
                        </div>

                        <div class="w-card">
                            <div class="w-meta" style="margin-top:0;">"WASAPI FFT · 14-BAND PREVIEW"</div>
                            <div class="fft-bars">
                                {fft_heights.into_iter().enumerate().map(|(i, h)| {
                                    let bar_style = move || {
                                        let active = playing.get() && !pause_active();
                                        let scaled = if active { h } else { 5 + (i % 3) * 2 };
                                        format!("height:{scaled}px;")
                                    };
                                    view! { <span class="fft-bar" style=bar_style></span> }
                                }).collect_view()}
                            </div>
                            <div class="w-meta" style="margin-top:0.75rem;">
                                {move || if pause_active() { "0% GPU Idle Sleep Active" } else { "DwmFlush Sync · Zero WebView" }}
                            </div>
                        </div>
                    </div>
                </div>

                <Show when=move || dock_mode.get() != "topbar">
                    <div class="dock-wrap">
                        <div
                            class=dock_class
                            on:mouseleave=move |_| set_hover_idx.set(None)
                        >
                            {dock_apps.into_iter().enumerate().map(|(idx, abbr)| {
                                let label = dock_labels[idx];
                                let cls = if idx < 4 { "dock-icon running" } else { "dock-icon" };
                                view! {
                                    <button
                                        type="button"
                                        class=cls
                                        title=label
                                        style=move || icon_scale(idx)
                                        on:mouseenter=move |_| set_hover_idx.set(Some(idx))
                                    >
                                        {abbr}
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                    </div>
                </Show>
            </div>
        </div>
    }
}
