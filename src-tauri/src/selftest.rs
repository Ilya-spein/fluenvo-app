//! Developer-only check, compiled with `--features selftest`. Runs a script inside the live page
//! and prints what happened. FLUENVO_SELFTEST=links (default) or mic.
//! External links are only logged, unless FLUENVO_SELFTEST_OPEN is set.
//! The page reports back through document.title, so it needs no access to the Tauri API.

use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{webview::PageLoadEvent, Wry};

type Builder<'a> = tauri::WebviewWindowBuilder<'a, Wry, tauri::App>;

static STARTED: AtomicBool = AtomicBool::new(false);

pub fn attach(builder: Builder<'_>) -> Builder<'_> {
    // The GitHub machine has no microphone. The first flag is wry's default, which this call replaces.
    #[cfg(windows)]
    let builder = builder.additional_browser_args(
        "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --use-fake-device-for-media-stream",
    );
    builder
        .on_document_title_changed(|_, title| eprintln!("[selftest] title {title}"))
        .on_page_load(|window, payload| {
            eprintln!("[selftest] load {:?} {}", payload.event(), payload.url());
            if payload.event() == PageLoadEvent::Finished && !STARTED.swap(true, Ordering::SeqCst) {
                let script = match std::env::var("FLUENVO_SELFTEST").as_deref() {
                    Ok("mic") => include_str!("selftest_mic.js"),
                    _ => include_str!("selftest_links.js"),
                };
                let _ = window.eval(script);
            }
        })
}
