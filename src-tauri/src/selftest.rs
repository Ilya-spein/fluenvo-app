//! Developer-only check, compiled with `--features selftest`. Runs a script inside the page
//! and prints what happened. FLUENVO_SELFTEST=links (default), mic or a path to a .js file.
//! Links the page opens itself (opener plugin) really open in the browser. Those that reach
//! links::open_external are only logged, unless FLUENVO_SELFTEST_OPEN is set.
//! FLUENVO_SELFTEST_OFFLINE (macOS 14+) sends all the page's traffic to a closed local port, as if
//! there were no network; the computer's own network is not touched.
//! The page reports back through document.title.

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
    #[cfg(target_os = "macos")]
    let builder = if std::env::var_os("FLUENVO_SELFTEST_OFFLINE").is_some() {
        builder.proxy_url("http://127.0.0.1:9".parse().expect("constant URL"))
    } else {
        builder
    };
    builder
        .on_document_title_changed(|_, title| eprintln!("[selftest] title {title}"))
        .on_page_load(|window, payload| {
            eprintln!("[selftest] load {:?} {}", payload.event(), payload.url());
            if payload.event() == PageLoadEvent::Finished && !STARTED.swap(true, Ordering::SeqCst) {
                let script = match std::env::var("FLUENVO_SELFTEST").as_deref() {
                    Ok("mic") => include_str!("selftest_mic.js").to_owned(),
                    Ok(path) if path.ends_with(".js") => std::fs::read_to_string(path).expect("self-check script"),
                    _ => include_str!("selftest_links.js").to_owned(),
                };
                let _ = window.eval(script);
            }
        })
}
