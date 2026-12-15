//! Decides what happens to a URL the page wants to go to.

use tauri::{AppHandle, Url};

#[derive(Debug, PartialEq)]
pub enum Route {
    /// Stay in the app window.
    InApp,
    /// Hand over to the system browser (or mail client).
    External,
    /// Do nothing. Lessons contain other people's text, so file:, custom app schemes etc. are never launched.
    Block,
}

/// The interface packed into the app. Tauri serves it from `tauri://localhost` on macOS and from
/// `http://tauri.localhost` on Windows (https only with `use_https_scheme`, which we do not set).
fn is_bundle(url: &Url) -> bool {
    let (scheme, host) = if cfg!(windows) { ("http", "tauri.localhost") } else { ("tauri", "localhost") };
    url.scheme() == scheme && url.host_str() == Some(host) && url.port().is_none()
}

/// Navigation of the main window itself. Only the packed interface lives in it: our own site
/// (the payment page, the blog) opens in the browser like any other.
pub fn route(url: &Url) -> Route {
    match url.scheme() {
        _ if is_bundle(url) => Route::InApp,
        "about" | "blob" => Route::InApp,
        _ => route_new_window(url),
    }
}

/// window.open and target=_blank: never in the app. An address inside the packed interface means
/// nothing to a browser, so that one goes nowhere.
pub fn route_new_window(url: &Url) -> Route {
    match url.scheme() {
        _ if is_bundle(url) => Route::Block,
        "http" | "https" | "mailto" | "tel" => Route::External,
        _ => Route::Block,
    }
}

pub fn open_external(app: &AppHandle, url: &Url) {
    #[cfg(feature = "selftest")]
    {
        eprintln!("[selftest] EXTERNAL {url}");
        if std::env::var_os("FLUENVO_SELFTEST_OPEN").is_none() {
            return;
        }
    }
    use tauri_plugin_opener::OpenerExt;
    if let Err(e) = app.opener().open_url(url.as_str(), None::<&str>) {
        eprintln!("cannot open link in the system browser: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(u: &str) -> Route {
        route(&Url::parse(u).unwrap())
    }

    #[test]
    fn main_window_navigation() {
        let (own, foreign) = if cfg!(windows) {
            ("http://tauri.localhost", "tauri://localhost/")
        } else {
            ("tauri://localhost", "http://tauri.localhost/")
        };
        assert_eq!(r(&format!("{own}/")), Route::InApp);
        assert_eq!(r(&format!("{own}/?demo=1#/terms")), Route::InApp);
        assert_ne!(r(foreign), Route::InApp);
        assert_ne!(r(&format!("{own}.evil.com/")), Route::InApp);
        assert_ne!(r(&format!("{own}:8080/")), Route::InApp);
        assert_eq!(r("https://www.fluenvo.com/app#/terms"), Route::External);
        assert_eq!(r("about:blank"), Route::InApp);
        assert_eq!(r("blob:https://x/1"), Route::InApp);
        assert_eq!(r("https://fluenvo.com/app"), Route::External);
        assert_eq!(r("https://www.fluenvo.com.evil.com/app"), Route::External);
        assert_eq!(r("https://www.fluenvo.com@evil.com/"), Route::External);
        assert_eq!(r("http://www.fluenvo.com/app"), Route::External);
        assert_eq!(r("mailto:a@b.c"), Route::External);
        assert_eq!(r("file:///etc/passwd"), Route::Block);
        assert_eq!(r("slack://open"), Route::Block);
    }

    #[test]
    fn new_windows_never_stay_in_app() {
        let f = |u: &str| route_new_window(&Url::parse(u).unwrap());
        assert_eq!(f("https://www.fluenvo.com/app#/terms"), Route::External);
        assert_eq!(f("https://t.me/share/url"), Route::External);
        assert_eq!(f("about:blank"), Route::Block);
        assert_eq!(f("tauri://localhost/#/terms"), Route::Block);
        #[cfg(windows)]
        assert_eq!(f("http://tauri.localhost/#/terms"), Route::Block);
    }
}
