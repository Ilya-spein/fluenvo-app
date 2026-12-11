// No console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod auth_link;
mod links;
#[cfg(target_os = "macos")]
mod macos_frames;
#[cfg(feature = "selftest")]
mod selftest;

use links::Route;
use tauri_plugin_deep_link::DeepLinkExt;
use tauri::{
    webview::{NewWindowResponse, PermissionKind, PermissionResponse},
    WebviewUrl, WebviewWindowBuilder,
};

#[cfg(target_os = "macos")]
fn macos_user_agent() -> objc2::rc::Retained<objc2_web_kit::WKWebViewConfiguration> {
    let mtm = objc2::MainThreadMarker::new().expect("setup runs on the main thread");
    let name = concat!("FluenvoDesktop/", env!("CARGO_PKG_VERSION"));
    unsafe {
        let config = objc2_web_kit::WKWebViewConfiguration::new(mtm);
        config.setApplicationNameForUserAgent(Some(&objc2_foundation::NSString::from_str(name)));
        config
    }
}

fn main() {
    tauri::Builder::default()
        // Must be the first plugin. A second launch only brings the running window forward; a
        // fluenvo:// link it was started with goes to on_open_url below (Windows, Linux).
        .plugin(tauri_plugin_single_instance::init(|app, _, _| auth_link::focus(app)))
        .plugin(tauri_plugin_deep_link::init())
        // The plugin's own click handler must stay off: it swallows every target=_blank click and
        // calls the Tauri API, which our remote page has no access to, so such links would be dead.
        // on_navigation / on_new_window below handle them in Rust instead.
        .plugin(
            tauri_plugin_opener::Builder::new()
                .open_js_links_on_click(false)
                .build(),
        )
        .setup(|app| {
            let nav_app = app.handle().clone();
            let new_window_app = app.handle().clone();

            // The app may have been closed while the user was in the browser: then the link starts it.
            let link_app = app.handle().clone();
            app.deep_link()
                .on_open_url(move |event| auth_link::open(&link_app, &event.urls()));
            let start_link = app.deep_link().get_current()?.unwrap_or_default();
            let start = match start_link.iter().find_map(auth_link::target) {
                Some(url) => {
                    auth_link::log(&url);
                    url
                }
                None => auth_link::SIGN_IN_URL.parse()?,
            };

            let builder = WebviewWindowBuilder::new(
                app,
                "main",
                WebviewUrl::External(start),
            )
            .title("Fluenvo")
            .inner_size(1280.0, 820.0)
            // Let the page receive dropped files itself, as in a browser.
            .disable_drag_drop_handler()
            .on_navigation(move |url| match links::route(url) {
                Route::InApp => true,
                Route::External => {
                    links::open_external(&nav_app, url);
                    false
                }
                Route::Block => false,
            })
            .on_new_window(move |url, _| {
                if links::route_new_window(&url) == Route::External {
                    links::open_external(&new_window_app, &url);
                }
                NewWindowResponse::Deny
            })
            // macOS still shows its own "Fluenvo would like to access the microphone" dialog;
            // this only skips a second, per-site question from the webview.
            .on_permission_request(|_, kind| match kind {
                PermissionKind::Microphone => PermissionResponse::Allow,
                _ => PermissionResponse::Default,
            });

            // The site recognises the app by this suffix (src/lib/desktopAuth.ts there). It is added to
            // the normal user agent; user_agent() would replace it whole.
            #[cfg(target_os = "macos")]
            let builder = builder.with_webview_configuration(macos_user_agent());

            #[cfg(feature = "selftest")]
            let builder = selftest::attach(builder);

            let _window = builder.build()?;
            #[cfg(target_os = "macos")]
            if !cfg!(feature = "selftest") || std::env::var_os("FLUENVO_NO_PROXY").is_none() {
                macos_frames::install(&_window)?;
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Fluenvo");
}
