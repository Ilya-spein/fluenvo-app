//! Auto-update. On start the app looks for a newer version in the public fluenvo-releases
//! repository (address and public key are in tauri.conf.json), downloads it in the background and
//! only then asks whether to restart. A package not signed with our key is refused by the plugin.
//!
//! The page has one way in: `update_now`, behind the button of the "Update the app" screen. It shows
//! that screen when the server no longer supports this version.

use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};
use tauri_plugin_updater::UpdaterExt;

struct Text {
    question: &'static str,
    restart: &'static str,
    later: &'static str,
    failed: &'static str,
}

const RU: Text = Text {
    question: "Доступна новая версия Fluenvo. Перезапустить?",
    restart: "Перезапустить",
    later: "Позже",
    failed: "Не удалось обновить Fluenvo. Попробуйте позже.",
};
const EN: Text = Text {
    question: "A new version of Fluenvo is available. Restart now?",
    restart: "Restart",
    later: "Later",
    failed: "Fluenvo could not be updated. Please try again later.",
};
const ES: Text = Text {
    question: "Hay una nueva versión de Fluenvo. ¿Reiniciar ahora?",
    restart: "Reiniciar",
    later: "Más tarde",
    failed: "No se pudo actualizar Fluenvo. Inténtalo más tarde.",
};
const VI: Text = Text {
    question: "Đã có phiên bản Fluenvo mới. Khởi động lại ngay?",
    restart: "Khởi động lại",
    later: "Để sau",
    failed: "Không thể cập nhật Fluenvo. Vui lòng thử lại sau.",
};

/// `locale` is what the system reports: "ru-RU", "es_MX", "vi"…
fn text(locale: &str) -> &'static Text {
    match locale.split(['-', '_']).next().unwrap_or_default().to_ascii_lowercase().as_str() {
        "ru" => &RU,
        "es" => &ES,
        "vi" => &VI,
        _ => &EN,
    }
}

pub fn check_on_start(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        // Offline or GitHub is down: nothing to tell the user, the next start tries again.
        if let Err(e) = run(&app).await {
            eprintln!("update check failed: {e}");
        }
    });
}

/// Download, install and restart without asking: the user has just pressed "Update". Comes back only
/// when that is impossible; the page then opens the download page.
#[tauri::command]
pub async fn update_now(app: AppHandle) -> Result<(), String> {
    let found = async { app.updater()?.check().await }.await;
    let Some(update) = found.map_err(|e| e.to_string())? else {
        return Err("no newer version".into());
    };
    update.download_and_install(|_, _| {}, || {}).await.map_err(|e| e.to_string())?;
    app.restart()
}

async fn run(app: &AppHandle) -> tauri_plugin_updater::Result<()> {
    let Some(update) = app.updater()?.check().await? else {
        return Ok(());
    };
    let package = update.download(|_, _| {}, || {}).await?;

    let text = text(&sys_locale::get_locale().unwrap_or_default());
    let message = |body: &str| {
        let dialog = app.dialog().message(body).title("Fluenvo");
        match app.get_webview_window("main") {
            Some(window) => dialog.parent(&window),
            None => dialog,
        }
    };
    let agreed = message(text.question)
        .buttons(MessageDialogButtons::OkCancelCustom(text.restart.into(), text.later.into()))
        .blocking_show();
    if !agreed {
        return Ok(());
    }
    // On Windows this starts the installer and ends the process; the installer reopens the app.
    if let Err(e) = update.install(package) {
        message(text.failed).kind(MessageDialogKind::Error).blocking_show();
        return Err(e);
    }
    app.restart()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn question_follows_the_system_language() {
        assert_eq!(text("ru-RU").question, "Доступна новая версия Fluenvo. Перезапустить?");
        assert_eq!(text("es_MX").question, ES.question);
        assert_eq!(text("VI").question, VI.question);
        for other in ["en-US", "de-DE", "est", ""] {
            assert_eq!(text(other).question, EN.question, "{other}");
        }
    }
}
