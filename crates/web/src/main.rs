mod components;
mod data;
mod pages;

use components::{SculptDock, SiteFooter, SiteHeader};
use leptos::prelude::*;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::path;
use pages::{ChangelogPage, DocsPage, DownloadPage, HomePage, PackagesPage};

#[component]
fn App() -> impl IntoView {
    view! {
        <Router>
            <SiteHeader />
            <Routes fallback=|| view! { <HomePage /> }>
                <Route path=path!("/") view=HomePage />
                <Route path=path!("/packages") view=PackagesPage />
                <Route path=path!("/download") view=DownloadPage />
                <Route path=path!("/docs") view=DocsPage />
                <Route path=path!("/changelog") view=ChangelogPage />
            </Routes>
            <SiteFooter />
            <SculptDock />
        </Router>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}
