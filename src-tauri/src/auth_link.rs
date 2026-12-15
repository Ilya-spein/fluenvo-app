//! `fluenvo://` links: the browser sends the user back to the app with them.
//!
//!   fluenvo://auth?code=… | ?error=… | ?confirmed=1   sign-in, e-mail confirmation, password reset
//!   fluenvo://invite/<token>                          a tutor's invitation
//!   fluenvo://paid                                    back from the payment page
//!
//! The deep-link plugin delivers the address to the page: the `deep-link://new-url` event, or
//! `get_current` when the link started the app. The window is never navigated. Any web page can open
//! such a link, so both sides check it by the same rules: the page before using a value
//! (`parseDeepLink` in src/platform/deepLink.ts there), this file before bringing the window forward.

use tauri::{AppHandle, Manager, Url};

/// What the link is, for the log. None: not our link, ignore it.
pub fn kind(link: &Url) -> Option<&'static str> {
    if link.scheme() != "fluenvo" {
        return None;
    }
    let path = link.path().trim_matches('/');
    match link.host_str()? {
        "auth" if path.is_empty() => {
            let has = |name: &str| link.query_pairs().any(|(k, v)| k == name && is_plain(&v, 256));
            Some(if has("code") {
                "auth code"
            } else if has("error") {
                "auth error"
            } else if link.query_pairs().any(|(k, v)| k == "confirmed" && v == "1") {
                "auth confirmed"
            } else {
                "auth, no result in it"
            })
        }
        "invite" if is_plain(path, 200) => Some("invite"),
        "paid" if path.is_empty() => Some("paid"),
        _ => None,
    }
}

fn is_plain(v: &str, max: usize) -> bool {
    (1..=max).contains(&v.len()) && v.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.~".contains(&b))
}

/// Codes and tokens are secrets until they are used, so only the kind is logged.
pub fn received(app: &AppHandle, links: &[Url]) {
    if let Some(kind) = links.iter().find_map(kind) {
        eprintln!("link received: {kind}");
        focus(app);
    }
}

pub fn focus(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn k(link: &str) -> Option<&'static str> {
        kind(&Url::parse(link).unwrap())
    }

    #[test]
    fn our_links_are_recognised() {
        assert_eq!(k("fluenvo://auth?code=3f2a-9b_c"), Some("auth code"));
        assert_eq!(k("fluenvo://auth/?code=3f2a-9b_c&error=x"), Some("auth code"));
        assert_eq!(k("fluenvo://auth?error=access_denied"), Some("auth error"));
        assert_eq!(k("fluenvo://auth?confirmed=1"), Some("auth confirmed"));
        assert_eq!(k("fluenvo://invite/AbC-12_3"), Some("invite"));
        assert_eq!(k("fluenvo://paid"), Some("paid"));
    }

    #[test]
    fn malformed_values_do_not_count() {
        let long = format!("fluenvo://auth?code={}", "a".repeat(257));
        for link in [
            "fluenvo://auth",
            "fluenvo://auth?code=",
            "fluenvo://auth?code=a%26next%3Dhttps://evil.com",
            "fluenvo://auth?code=a%23access_token%3Dx",
            "fluenvo://auth?next=https://evil.com#access_token=x",
            long.as_str(),
        ] {
            assert_eq!(k(link), Some("auth, no result in it"), "{link}");
        }
        for link in ["fluenvo://invite", "fluenvo://invite/a/b", "fluenvo://invite/a%20b", "fluenvo://paid/x", "fluenvo://auth/x?code=a"] {
            assert_eq!(k(link), None, "{link}");
        }
    }

    #[test]
    fn other_links_are_ignored() {
        assert_eq!(k("fluenvo://settings?code=a"), None);
        assert_eq!(k("fluenvo://auth.evil.com?code=a"), None);
        assert_eq!(k("https://auth?code=a"), None);
    }
}
