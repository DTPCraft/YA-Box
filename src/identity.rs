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

/// Where a service's keys are kept in the settings (the Google services share Drive's).
pub fn settings_key(backend: &str) -> String {
    if backend.starts_with("google") || backend == "drive" {
        "drive".into()
    } else {
        backend.to_string()
    }
}

/// Google: its sign-in only works with YA! Box's own key (the engine's shared one is retired and
/// rate-limited, and shows another app's name and icon).
pub fn needs_own_key(backend: &str) -> bool {
    backend.starts_with("google") || backend == "drive"
}

/// The console pages where YA! Box is registered at a service, in order (what each one does and
/// its address): straight to the form, so it takes a few clicks.
pub fn console_steps(backend: &str) -> Vec<(&'static str, &'static str)> {
    use crate::i18n::t;
    match backend {
        b if needs_own_key(b) => vec![
            (t("1. Crear el proyecto «YA! Box»", "1. Create the «YA! Box» project"), "https://console.cloud.google.com/projectcreate"),
            (t("2. Activar la API de Drive", "2. Turn on the Drive API"), "https://console.cloud.google.com/apis/library/drive.googleapis.com"),
            (t("3. Nombre e icono de la app", "3. The app's name and icon"), "https://console.cloud.google.com/auth/branding"),
            (t("4. Crear el ID de cliente (app de escritorio)", "4. Create the client ID (desktop app)"), "https://console.cloud.google.com/auth/clients/create"),
            // While the app is «in testing», only these accounts may sign in (Error 403: access_denied).
            (t("5. Añadir tu cuenta en Usuarios de prueba", "5. Add your account under Test users"), "https://console.cloud.google.com/auth/audience"),
        ],
        "onedrive" => vec![(t("Registrar la app «YA! Box»", "Register the «YA! Box» app"), "https://entra.microsoft.com/#view/Microsoft_AAD_RegisteredApps/CreateApplicationBlade")],
        "dropbox" => vec![(t("Crear la app «YA! Box»", "Create the «YA! Box» app"), "https://www.dropbox.com/developers/apps/create")],
        "box" => vec![(t("Crear la app «YA! Box»", "Create the «YA! Box» app"), "https://app.box.com/developers/console/newapp")],
        "pcloud" => vec![(t("Crear la app «YA! Box»", "Create the «YA! Box» app"), "https://docs.pcloud.com/my_apps/")],
        "yandex" => vec![(t("Crear la app «YA! Box»", "Create the «YA! Box» app"), "https://oauth.yandex.com/client/new")],
        "zoho" => vec![(t("Crear la app «YA! Box»", "Create the «YA! Box» app"), "https://api-console.zoho.com/add")],
        _ => vec![],
    }
}

/// YA! Box's icon at the sizes the consoles ask for (Google 120 px, Microsoft and the rest up to
/// 512), written to a folder that opens in Finder or Explorer: uploaded there, the sign-in page
/// shows YA! Box's icon.
pub fn reveal_icon() {
    let dir = crate::paths::cache_dir().join("YA! Box icono");
    let _ = std::fs::create_dir_all(&dir);
    for px in [120u32, 256, 512] {
        if let Ok(png) = crate::icons::svg_png(crate::icons::app_svg(false), px) {
            let _ = std::fs::write(dir.join(format!("YA-Box-{px}.png")), png);
        }
    }
    crate::mounts::open_folder(&dir.display().to_string());
}

/// Opens the step-by-step guide (IDENTIDAD-ANTE-LOS-SERVICIOS.md): the project's copy while
/// developing, else the one on GitHub.
pub fn open_guide() {
    let local = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("IDENTIDAD-ANTE-LOS-SERVICIOS.md");
    if local.exists() && crate::mounts::CAN_MOUNT {
        crate::mounts::open_folder(&local.display().to_string());
    } else {
        crate::mounts::open_url("https://github.com/DTPCraft/YA-Box/blob/main/IDENTIDAD-ANTE-LOS-SERVICIOS.md");
    }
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

/// A service's error about YA! Box's own key, in plain words with its fix (None: another error).
pub fn explain(err: &str) -> Option<String> {
    use crate::i18n::t;
    let e = err.to_lowercase();
    let text = if e.contains("has been deleted") && (e.contains("consumer_invalid") || e.contains("project")) {
        t(
            "El proyecto de Google Cloud de la clave de YA! Box ya no existe (se borró). Restáuralo en la consola (Administrar recursos, antes de 30 días) o crea uno nuevo con su ID de cliente; pon el ID y el secreto en Ayuda ▸ Identidad de YA! Box… y usa Discos ▸ Volver a iniciar sesión en este disco.",
            "The Google Cloud project of YA! Box's key no longer exists (it was deleted). Restore it in the console (Manage resources, within 30 days) or create a new one with its client ID; put the ID and secret in Help ▸ YA! Box's identity… and use Disks ▸ Sign in again on this disk.",
        )
    } else if e.contains("service_disabled") || e.contains("accessnotconfigured") || e.contains("has not been used in project") {
        t(
            "La API de Google Drive no está activada en el proyecto de la clave de YA! Box: actívala en la consola (APIs y servicios ▸ Biblioteca ▸ Google Drive API ▸ Habilitar), espera un par de minutos y vuelve a montar.",
            "The Google Drive API isn't turned on in the project of YA! Box's key: turn it on in the console (APIs & Services ▸ Library ▸ Google Drive API ▸ Enable), wait a couple of minutes and mount again.",
        )
    } else if e.contains("invalid_grant") || e.contains("expired or revoked") {
        t(
            "El permiso del servicio caducó o se retiró (en Google, las apps «en pruebas» caducan a los 7 días): usa Discos ▸ Volver a iniciar sesión.",
            "The service's permission expired or was withdrawn (on Google, apps «in testing» expire after 7 days): use Disks ▸ Sign in again.",
        )
    } else if e.contains("unauthorized_client") {
        t(
            "Este disco se conectó con otra clave de YA! Box: usa Discos ▸ Volver a iniciar sesión para pasarlo a la de ahora.",
            "This disk was connected with another key of YA! Box: use Disks ▸ Sign in again to move it to the current one.",
        )
    } else if e.contains("invalid_client") || e.contains("deleted_client") {
        t(
            "El ID o el secreto de YA! Box no son válidos en el servicio: revísalos en Ayuda ▸ Identidad de YA! Box… y usa Discos ▸ Volver a iniciar sesión.",
            "YA! Box's ID or secret isn't valid at the service: check them in Help ▸ YA! Box's identity… and use Disks ▸ Sign in again.",
        )
    } else if e.contains("ratelimitexceeded") || e.contains("rate_limit_exceeded") {
        t("El servicio limita las peticiones de esta clave por ahora: espera unos minutos y vuelve a intentarlo.", "The service is limiting this key's requests for now: wait a few minutes and try again.")
    } else {
        return None;
    };
    Some(text.to_string())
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
    fn google_errors_get_their_fix() {
        let deleted = "couldn't find root directory ID: googleapi: Error 403: Project #228849903188 has been deleted. \"reason\": \"CONSUMER_INVALID\"";
        assert!(super::explain(deleted).unwrap().contains("Google Cloud"));
        assert!(super::explain("Google Drive API has not been used in project 1 before or it is disabled. SERVICE_DISABLED").is_some());
        assert!(super::explain("oauth2: \"invalid_grant\" \"Token has been expired or revoked.\"").is_some());
        assert!(super::explain("directory not found").is_none());
    }

    #[test]
    fn settings_keys_win() {
        let mut s = crate::model::Settings::default();
        s.identity.insert("drive".into(), super::Keys { client_id: "abc".into(), client_secret: "x".into() });
        assert_eq!(super::keys_for(&s, "google photos").unwrap().client_id, "abc");
    }
}
