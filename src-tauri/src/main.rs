// No console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod auth_link;
mod links;
#[cfg(target_os = "macos")]
mod macos_frames;
#[cfg(feature = "selftest")]
mod selftest;
mod updater;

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

/// WebView2 only lets us replace the whole user agent, so its normal one is rebuilt here with our
/// suffix. `version` is the WebView2 version, e.g. "143.0.3650.80".
#[cfg(any(windows, test))]
fn windows_user_agent(version: &str) -> String {
    let major = version.split('.').next().unwrap_or_default();
    format!(
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) \
         Chrome/{major}.0.0.0 Safari/537.36 Edg/{major}.0.0.0 FluenvoDesktop/{}",
        env!("CARGO_PKG_VERSION")
    )
}

fn main() {
    tauri::Builder::default()
        // Must be the first plugin. A second launch only brings the running window forward; a
        // fluenvo:// link it was started with goes to on_open_url below (Windows, Linux).
        .plugin(tauri_plugin_single_instance::init(|app, _, _| auth_link::focus(app)))
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        // The plugin's own click handler stays off: the page routes its links itself
        // (src/platform/openExternal.ts there), on_navigation / on_new_window below catch the rest.
        .plugin(
            tauri_plugin_opener::Builder::new()
                .open_js_links_on_click(false)
                .build(),
        )
        .invoke_handler(tauri::generate_handler![updater::update_now])
        .setup(|app| {
            let nav_app = app.handle().clone();
            let new_window_app = app.handle().clone();

            // The page gets the links from the plugin itself: the event while it is running, get_current()
            // when the link started the app. Here the window only comes forward.
            let link_app = app.handle().clone();
            app.deep_link()
                .on_open_url(move |event| auth_link::received(&link_app, &event.urls()));
            auth_link::received(app.handle(), &app.deep_link().get_current()?.unwrap_or_default());

            let builder = WebviewWindowBuilder::new(
                app,
                "main",
                WebviewUrl::App("index.html".into()),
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
            // this only skips a second, per-site question from the webview. On Windows this is the
            // only question. The window never leaves the packed interface, and an embedded player gets
            // the microphone only if our page delegates it (allow="microphone").
            .on_permission_request(|_, kind| match kind {
                PermissionKind::Microphone => PermissionResponse::Allow,
                _ => PermissionResponse::Default,
            });

            // The server's logs and analytics recognise the app by this suffix. It is added to
            // the normal user agent; user_agent() would replace it whole.
            #[cfg(target_os = "macos")]
            let builder = builder.with_webview_configuration(macos_user_agent());
            #[cfg(windows)]
            let builder = builder.user_agent(&windows_user_agent(&tauri::webview_version()?));

            #[cfg(feature = "selftest")]
            let builder = selftest::attach(builder);

            let _window = builder.build()?;
            // Not needed on Windows: WebView2 reports only main-frame navigations to on_navigation.
            #[cfg(target_os = "macos")]
            if !cfg!(feature = "selftest") || std::env::var_os("FLUENVO_NO_PROXY").is_none() {
                macos_frames::install(&_window)?;
            }
            if !cfg!(debug_assertions) && !cfg!(feature = "selftest") {
                updater::check_on_start(app.handle().clone());
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Fluenvo");
}

#[cfg(test)]
mod tests {
    #[test]
    fn windows_user_agent_is_edge_plus_our_suffix() {
        assert_eq!(
            super::windows_user_agent("143.0.3650.80"),
            concat!(
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) ",
                "Chrome/143.0.0.0 Safari/537.36 Edg/143.0.0.0 FluenvoDesktop/",
                env!("CARGO_PKG_VERSION")
            )
        );
    }
}
