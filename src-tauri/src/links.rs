//! Decides what happens to a URL the page wants to go to.

use tauri::{AppHandle, Url};

pub const APP_URL: &str = "https://www.fluenvo.com/app";
const APP_HOST: &str = "www.fluenvo.com";

#[derive(Debug, PartialEq)]
pub enum Route {
    /// Stay in the app window.
    InApp,
    /// Hand over to the system browser (or mail client).
    External,
    /// Do nothing. The page is remote content, so file:, custom app schemes etc. are never launched.
    Block,
}

/// Navigation of the main window itself.
pub fn route(url: &Url) -> Route {
    match url.scheme() {
        "https" if url.host_str() == Some(APP_HOST) => Route::InApp,
        "about" | "blob" => Route::InApp,
        _ => route_new_window(url),
    }
}

/// window.open and target=_blank: never in the app, even for our own host.
pub fn route_new_window(url: &Url) -> Route {
    match url.scheme() {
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
        assert_eq!(r("https://www.fluenvo.com/app#/terms"), Route::InApp);
        assert_eq!(r("about:blank"), Route::InApp);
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
    }
}
