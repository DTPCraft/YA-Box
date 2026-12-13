//! How YA! Box introduces itself to the services that sign in in the web browser: with its own
//! «app» registered at each one (a client ID and, for most, a client secret), so the sign-in page
//! says «YA! Box quiere acceder a tu cuenta» and the service counts YA! Box's own use. Each owner
//! registers YA! Box once at the service's developer console (IDENTIDAD-ANTE-LOS-SERVICIOS.md, step
//! by step) and gives the keys to YA! Box: in Ajustes ▸ Identidad, or when building it (the
//! `YABOX_<SERVICIO>_CLIENT_ID` and `…_CLIENT_SECRET` variables, which GitHub takes from the
//! repository's secrets). Google no longer accepts the engine's shared keys at all.

use serde::{Deserialize, Serialize};

/// A service where YA! Box can be registered.
pub struct Service {
    /// The engine's kind of storage.
    pub backend: &'static str,
    pub name: &'static str,
    /// Where the owner registers YA! Box.
    pub console: &'static str,
    /// The address the service must send people back to (registered with the app).
    pub redirect: &'static str,
    /// Its keys as built into YA! Box (from the build's environment), if they were.
    pub built_in: (Option<&'static str>, Option<&'static str>),
}

const LOCAL: &str = "http://127.0.0.1:53682/";
const LOCALHOST: &str = "http://localhost:53682/";

pub const SERVICES: &[Service] = &[
    Service { backend: "drive", name: "Google Drive", console: "https://console.cloud.google.com/apis/credentials", redirect: LOCAL, built_in: (option_env!("YABOX_GOOGLE_CLIENT_ID"), option_env!("YABOX_GOOGLE_CLIENT_SECRET")) },
    Service { backend: "google photos", name: "Google Fotos", console: "https://console.cloud.google.com/apis/credentials", redirect: LOCAL, built_in: (option_env!("YABOX_GOOGLE_CLIENT_ID"), option_env!("YABOX_GOOGLE_CLIENT_SECRET")) },
    Service { backend: "google cloud storage", name: "Google Cloud Storage", console: "https://console.cloud.google.com/apis/credentials", redirect: LOCAL, built_in: (option_env!("YABOX_GOOGLE_CLIENT_ID"), option_env!("YABOX_GOOGLE_CLIENT_SECRET")) },
    Service { backend: "onedrive", name: "OneDrive / SharePoint", console: "https://entra.microsoft.com/#view/Microsoft_AAD_RegisteredApps/ApplicationsListBlade", redirect: LOCALHOST, built_in: (option_env!("YABOX_MICROSOFT_CLIENT_ID"), option_env!("YABOX_MICROSOFT_CLIENT_SECRET")) },
    Service { backend: "dropbox", name: "Dropbox", console: "https://www.dropbox.com/developers/apps", redirect: LOCALHOST, built_in: (option_env!("YABOX_DROPBOX_CLIENT_ID"), option_env!("YABOX_DROPBOX_CLIENT_SECRET")) },
    Service { backend: "box", name: "Box", console: "https://app.box.com/developers/console", redirect: LOCAL, built_in: (option_env!("YABOX_BOX_CLIENT_ID"), option_env!("YABOX_BOX_CLIENT_SECRET")) },
    Service { backend: "pcloud", name: "pCloud", console: "https://docs.pcloud.com/my_apps/", redirect: LOCALHOST, built_in: (option_env!("YABOX_PCLOUD_CLIENT_ID"), option_env!("YABOX_PCLOUD_CLIENT_SECRET")) },
    Service { backend: "yandex", name: "Yandex Disk", console: "https://oauth.yandex.com/", redirect: LOCAL, built_in: (option_env!("YABOX_YANDEX_CLIENT_ID"), option_env!("YABOX_YANDEX_CLIENT_SECRET")) },
    Service { backend: "zoho", name: "Zoho WorkDrive", console: "https://api-console.zoho.com/", redirect: LOCALHOST, built_in: (option_env!("YABOX_ZOHO_CLIENT_ID"), option_env!("YABOX_ZOHO_CLIENT_SECRET")) },
];

/// The keys the owner gave in Ajustes ▸ Identidad, by kind of storage.
#[derive(Serialize, Deserialize, Clone, Default, PartialEq, Debug)]
pub struct Keys {
    pub client_id: String,
    pub client_secret: String,
}

pub fn service(backend: &str) -> Option<&'static Service> {
    SERVICES.iter().find(|s| s.backend == backend)
}

/// The keys to use for a kind of storage: the ones given in Ajustes first, else the ones built in.
pub fn keys_for(settings: &crate::model::Settings, backend: &str) -> Option<Keys> {
    if let Some(k) = settings.identity.get(backend).filter(|k| !k.client_id.trim().is_empty()) {
        return Some(k.clone());
    }
    // The Google services share one registration.
    if backend.starts_with("google") || backend == "drive" {
        for b in ["drive", "google photos", "google cloud storage"] {
            if let Some(k) = settings.identity.get(b).filter(|k| !k.client_id.trim().is_empty()) {
                return Some(k.clone());
            }
        }
    }
    let s = service(backend)?;
    match s.built_in {
        (Some(id), secret) if !id.is_empty() => Some(Keys { client_id: id.to_string(), client_secret: secret.unwrap_or("").to_string() }),
        _ => None,
    }
}

/// Engine texts shown to people speak of YA! Box (the engine is YA! Box's own).
pub fn brand(text: &str) -> String {
    let mut s = text.to_string();
    for (from, to) in [
        ("rclone config reconnect", "Volver a iniciar sesión en"),
        ("rclone's shared", "the shared"),
        ("authorize rclone", "authorize YA! Box"),
        ("Rclone", "YA! Box"),
        ("rclone", "YA! Box"),
    ] {
        s = s.replace(from, to);
    }
    s
}

#[cfg(test)]
mod tests {
    #[test]
    fn engine_words_become_ya_box() {
        assert_eq!(super::brand("please run \"rclone config reconnect gdrive:\""), "please run \"Volver a iniciar sesión en gdrive:\"");
        assert!(!super::brand("Rclone and rclone").contains("clone"));
    }

    #[test]
    fn settings_keys_win() {
        let mut s = crate::model::Settings::default();
        s.identity.insert("drive".into(), super::Keys { client_id: "abc".into(), client_secret: "x".into() });
        assert_eq!(super::keys_for(&s, "google photos").unwrap().client_id, "abc");
    }
}
