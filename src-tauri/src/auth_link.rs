//! Google sign-in. Google refuses to run inside a webview, so the consent happens in the system
//! browser and the result comes back as `fluenvo://auth?code=…` (or `?error=…`).
//!
//! Any web page can open such a link, so nothing in it is trusted: the window only ever goes to our
//! own sign-in page, with one checked value. A foreign code is useless there, because it can only be
//! exchanged together with the PKCE verifier kept by the page that started the sign-in.

use tauri::{AppHandle, Manager, Url};

pub const SIGN_IN_URL: &str = "https://www.fluenvo.com/app?entry=signin";

/// Where the window goes for this link. None: not our link, ignore it.
pub fn target(link: &Url) -> Option<Url> {
    if link.scheme() != "fluenvo" || link.host_str() != Some("auth") {
        return None;
    }
    let value = |name: &str| {
        link.query_pairs()
            .find(|(k, v)| k == name && is_plain(v))
            .map(|(_, v)| v.into_owned())
    };
    let mut url = Url::parse(SIGN_IN_URL).expect("constant URL");
    if let Some(code) = value("code") {
        url.query_pairs_mut().append_pair("desktop_code", &code);
    } else if let Some(error) = value("error") {
        url.query_pairs_mut().append_pair("desktop_error", &error);
    }
    Some(url)
}

fn is_plain(v: &str) -> bool {
    (1..=256).contains(&v.len()) && v.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
}

/// The link reached a running app.
pub fn open(app: &AppHandle, links: &[Url]) {
    let Some(url) = links.iter().find_map(target) else {
        return;
    };
    log(&url);
    focus(app);
    if let Some(window) = app.get_webview_window("main") {
        if let Err(e) = window.navigate(url) {
            eprintln!("cannot open the sign-in page: {e}");
        }
    }
}

pub fn focus(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// The code is a secret until it is used, so only its presence is logged.
pub fn log(url: &Url) {
    let what = url.query_pairs().map(|(k, _)| k.into_owned()).find(|k| k.starts_with("desktop_"));
    eprintln!("sign-in link received: {}", what.as_deref().unwrap_or("no result in it"));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(link: &str) -> Option<String> {
        target(&Url::parse(link).unwrap()).map(String::from)
    }

    #[test]
    fn passes_one_checked_value_to_the_sign_in_page() {
        let code = format!("{SIGN_IN_URL}&desktop_code=3f2a-9b_c");
        assert_eq!(t("fluenvo://auth?code=3f2a-9b_c").as_deref(), Some(code.as_str()));
        assert_eq!(t("fluenvo://auth/?code=3f2a-9b_c&error=x").as_deref(), Some(code.as_str()));
        let error = format!("{SIGN_IN_URL}&desktop_error=access_denied");
        assert_eq!(t("fluenvo://auth?error=access_denied").as_deref(), Some(error.as_str()));
    }

    #[test]
    fn unknown_or_malformed_values_never_reach_the_page() {
        for link in [
            "fluenvo://auth?test=1",
            "fluenvo://auth",
            "fluenvo://auth?code=",
            "fluenvo://auth?code=a%26next%3Dhttps://evil.com",
            "fluenvo://auth?code=a%23access_token%3Dx",
            "fluenvo://auth?next=https://evil.com#access_token=x",
        ] {
            assert_eq!(t(link).as_deref(), Some(SIGN_IN_URL), "{link}");
        }
        let long = format!("fluenvo://auth?code={}", "a".repeat(257));
        assert_eq!(t(&long).as_deref(), Some(SIGN_IN_URL));
    }

    #[test]
    fn other_links_are_ignored() {
        assert_eq!(t("fluenvo://settings?code=a"), None);
        assert_eq!(t("fluenvo://auth.evil.com?code=a"), None);
        assert_eq!(t("https://auth?code=a"), None);
    }
}
