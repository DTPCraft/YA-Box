//! The services YA! Box connects to. First, every one CloudMounter offers (Google Drive,
//! Dropbox, OneDrive, Box, pCloud, MEGA, Amazon S3, Backblaze B2, OpenStack Swift, WebDAV, SFTP
//! and FTP), then more the engine knows (iCloud Drive, Google Photos, Proton Drive, Yandex Disk,
//! Azure, SMB shares, encrypted folders, this computer's folders…) and, behind «Todos», every
//! other kind of storage rclone supports, with a form made from its own options.
//!
//! No logos: each service is shown by its name, a colour and a line icon of its kind.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Group {
    /// The services CloudMounter offers.
    Cloud,
    /// Servers and buckets.
    Server,
    /// More with YA! Box.
    More,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Text,
    Password,
    Number,
    Bool,
    /// A folder of this computer (a «Choose…» button beside it).
    Folder,
    /// A file of this computer (a key file).
    File,
    /// One of these values (value, label).
    Choice(&'static [(&'static str, &'static str)]),
    /// A disk already connected in YA! Box and a folder in it (encrypted folders).
    DriveFolder,
}

#[derive(Clone, Copy, Debug)]
pub struct Field {
    /// The engine's option name.
    pub key: &'static str,
    pub es: &'static str,
    pub en: &'static str,
    pub kind: Kind,
    pub required: bool,
    pub hint: &'static str,
    pub default: &'static str,
}

const fn f(key: &'static str, es: &'static str, en: &'static str, kind: Kind, required: bool, hint: &'static str, default: &'static str) -> Field {
    Field { key, es, en, kind, required, hint, default }
}

#[derive(Clone, Copy, Debug)]
pub struct Provider {
    pub id: &'static str,
    pub name: &'static str,
    /// The engine's kind of storage (rclone's backend name).
    pub backend: &'static str,
    pub color: [u8; 3],
    pub icon: &'static str,
    pub group: Group,
    /// Signs in through the web browser (OAuth).
    pub browser: bool,
    pub fields: &'static [Field],
    /// Options always set (e.g. which S3 it is).
    pub fixed: &'static [(&'static str, &'static str)],
    pub es: &'static str,
    pub en: &'static str,
}

const S3_REGIONS: &[(&str, &str)] = &[
    ("us-east-1", "US East (N. Virginia)"),
    ("us-east-2", "US East (Ohio)"),
    ("us-west-1", "US West (N. California)"),
    ("us-west-2", "US West (Oregon)"),
    ("ca-central-1", "Canada (Central)"),
    ("sa-east-1", "South America (São Paulo)"),
    ("eu-west-1", "Europe (Ireland)"),
    ("eu-west-2", "Europe (London)"),
    ("eu-west-3", "Europe (Paris)"),
    ("eu-central-1", "Europe (Frankfurt)"),
    ("eu-south-2", "Europe (Spain)"),
    ("eu-north-1", "Europe (Stockholm)"),
    ("ap-south-1", "Asia Pacific (Mumbai)"),
    ("ap-southeast-1", "Asia Pacific (Singapore)"),
    ("ap-southeast-2", "Asia Pacific (Sydney)"),
    ("ap-northeast-1", "Asia Pacific (Tokyo)"),
];

const S3_COMPAT: &[(&str, &str)] = &[
    ("Wasabi", "Wasabi"),
    ("DigitalOcean", "DigitalOcean Spaces"),
    ("Cloudflare", "Cloudflare R2"),
    ("Minio", "MinIO"),
    ("IDrive", "IDrive e2"),
    ("Scaleway", "Scaleway"),
    ("Linode", "Linode / Akamai"),
    ("Synology", "Synology C2"),
    ("Other", "Otro / Other"),
];

const WEBDAV_VENDORS: &[(&str, &str)] = &[
    ("nextcloud", "Nextcloud"),
    ("owncloud", "ownCloud"),
    ("sharepoint", "SharePoint"),
    ("fastmail", "Fastmail Files"),
    ("other", "Otro / Other"),
];

const USER: Field = f("user", "Usuario", "User name", Kind::Text, true, "", "");
const PASS: Field = f("pass", "Contraseña", "Password", Kind::Password, false, "", "");

pub const ALL: &[Provider] = &[
    // ---- The services CloudMounter offers ----
    Provider { id: "gdrive", name: "Google Drive", backend: "drive", color: [0x1F, 0xA4, 0x63], icon: "cloud", group: Group::Cloud, browser: true, fields: &[], fixed: &[("scope", "drive")], es: "Tu Google Drive y las unidades compartidas. Inicias sesión en el navegador.", en: "Your Google Drive and shared drives. You sign in in the web browser." },
    Provider { id: "dropbox", name: "Dropbox", backend: "dropbox", color: [0x00, 0x61, 0xFE], icon: "package", group: Group::Cloud, browser: true, fields: &[], fixed: &[], es: "Dropbox personal o de empresa. Inicias sesión en el navegador.", en: "Personal or business Dropbox. You sign in in the web browser." },
    Provider { id: "onedrive", name: "OneDrive", backend: "onedrive", color: [0x0F, 0x6C, 0xBD], icon: "cloud", group: Group::Cloud, browser: true, fields: &[], fixed: &[], es: "OneDrive personal, de empresa o un sitio de SharePoint. Inicias sesión en el navegador.", en: "Personal or business OneDrive, or a SharePoint site. You sign in in the web browser." },
    Provider { id: "box", name: "Box", backend: "box", color: [0x00, 0x61, 0xD5], icon: "package", group: Group::Cloud, browser: true, fields: &[], fixed: &[], es: "Tu cuenta de Box. Inicias sesión en el navegador.", en: "Your Box account. You sign in in the web browser." },
    Provider { id: "pcloud", name: "pCloud", backend: "pcloud", color: [0x17, 0xBE, 0xD0], icon: "cloud", group: Group::Cloud, browser: true, fields: &[], fixed: &[], es: "pCloud (Europa o Estados Unidos). Inicias sesión en el navegador.", en: "pCloud (Europe or United States). You sign in in the web browser." },
    Provider { id: "mega", name: "MEGA", backend: "mega", color: [0xD9, 0x27, 0x2E], icon: "shield-check", group: Group::Cloud, browser: false, fields: &[f("user", "Correo de MEGA", "MEGA email", Kind::Text, true, "nombre@correo.com", ""), f("pass", "Contraseña", "Password", Kind::Password, true, "", "")], fixed: &[], es: "MEGA, con su cifrado de extremo a extremo.", en: "MEGA, with its end-to-end encryption." },
    Provider { id: "s3", name: "Amazon S3", backend: "s3", color: [0xFF, 0x99, 0x00], icon: "database", group: Group::Server, browser: false, fields: &[f("access_key_id", "ID de clave de acceso", "Access key ID", Kind::Text, true, "AKIA…", ""), f("secret_access_key", "Clave de acceso secreta", "Secret access key", Kind::Password, true, "", ""), f("region", "Región", "Region", Kind::Choice(S3_REGIONS), true, "", "us-east-1")], fixed: &[("provider", "AWS"), ("env_auth", "false")], es: "Tus buckets de Amazon S3 como un disco.", en: "Your Amazon S3 buckets as a disk." },
    Provider { id: "s3compat", name: "S3 compatible", backend: "s3", color: [0x6E, 0x56, 0xCF], icon: "database", group: Group::Server, browser: false, fields: &[f("provider", "Servicio", "Service", Kind::Choice(S3_COMPAT), true, "", "Wasabi"), f("access_key_id", "ID de clave de acceso", "Access key ID", Kind::Text, true, "", ""), f("secret_access_key", "Clave secreta", "Secret key", Kind::Password, true, "", ""), f("endpoint", "Dirección (endpoint)", "Endpoint", Kind::Text, true, "s3.eu-central-1.wasabisys.com", ""), f("region", "Región", "Region", Kind::Text, false, "", "")], fixed: &[("env_auth", "false")], es: "Wasabi, DigitalOcean Spaces, Cloudflare R2, MinIO, IDrive e2 y otros compatibles con S3.", en: "Wasabi, DigitalOcean Spaces, Cloudflare R2, MinIO, IDrive e2 and other S3-compatible storage." },
    Provider { id: "b2", name: "Backblaze B2", backend: "b2", color: [0xE2, 0x1E, 0x29], icon: "database", group: Group::Server, browser: false, fields: &[f("account", "keyID", "keyID", Kind::Text, true, "", ""), f("key", "applicationKey", "applicationKey", Kind::Password, true, "", "")], fixed: &[], es: "Backblaze B2 con una clave de aplicación.", en: "Backblaze B2 with an application key." },
    Provider { id: "swift", name: "OpenStack Swift", backend: "swift", color: [0xDA, 0x1A, 0x32], icon: "database", group: Group::Server, browser: false, fields: &[f("auth", "Dirección de autenticación", "Authentication URL", Kind::Text, true, "https://auth.cloud.ovh.net/v3", ""), USER, f("key", "Contraseña o clave", "Password or key", Kind::Password, true, "", ""), f("tenant", "Proyecto (tenant)", "Project (tenant)", Kind::Text, false, "", ""), f("domain", "Dominio del usuario", "User domain", Kind::Text, false, "Default", ""), f("region", "Región", "Region", Kind::Text, false, "", "")], fixed: &[], es: "OpenStack Swift (OVHcloud, Rackspace, Memset, tu propio servidor…).", en: "OpenStack Swift (OVHcloud, Rackspace, Memset, your own server…)." },
    Provider { id: "webdav", name: "WebDAV", backend: "webdav", color: [0x5A, 0x6B, 0x7B], icon: "globe", group: Group::Server, browser: false, fields: &[f("url", "Dirección", "URL", Kind::Text, true, "https://nube.ejemplo.com/remote.php/dav/files/usuario", ""), f("vendor", "Servidor", "Server", Kind::Choice(WEBDAV_VENDORS), true, "", "nextcloud"), USER, PASS], fixed: &[], es: "Nextcloud, ownCloud, SharePoint u otro servidor WebDAV.", en: "Nextcloud, ownCloud, SharePoint or another WebDAV server." },
    Provider { id: "sftp", name: "SFTP", backend: "sftp", color: [0x3B, 0x42, 0x52], icon: "terminal", group: Group::Server, browser: false, fields: &[f("host", "Servidor", "Host", Kind::Text, true, "servidor.ejemplo.com", ""), USER, f("port", "Puerto", "Port", Kind::Number, false, "22", "22"), f("pass", "Contraseña", "Password", Kind::Password, false, "", ""), f("key_file", "Archivo de clave (opcional)", "Key file (optional)", Kind::File, false, "~/.ssh/id_ed25519", "")], fixed: &[], es: "Un servidor SFTP/SSH, con contraseña o con clave.", en: "An SFTP/SSH server, with a password or a key." },
    Provider { id: "ftp", name: "FTP", backend: "ftp", color: [0x6B, 0x72, 0x80], icon: "server", group: Group::Server, browser: false, fields: &[f("host", "Servidor", "Host", Kind::Text, true, "ftp.ejemplo.com", ""), USER, f("port", "Puerto", "Port", Kind::Number, false, "21", "21"), f("pass", "Contraseña", "Password", Kind::Password, false, "", ""), f("explicit_tls", "Usar FTPS (TLS explícito)", "Use FTPS (explicit TLS)", Kind::Bool, false, "", "false")], fixed: &[], es: "Un servidor FTP o FTPS.", en: "An FTP or FTPS server." },
    // ---- More with YA! Box ----
    Provider { id: "local", name: "Carpeta de este equipo", backend: "alias", color: [0x8E, 0x8E, 0x93], icon: "monitor", group: Group::More, browser: false, fields: &[f("remote", "Carpeta", "Folder", Kind::Folder, true, "", "")], fixed: &[], es: "Una carpeta de tu disco o de un disco externo, para buscar duplicados, renombrar e indexar.", en: "A folder of your disk or an external drive, to find duplicates, rename and index." },
    Provider { id: "crypt", name: "Carpeta cifrada", backend: "crypt", color: [0x2F, 0x2F, 0x34], icon: "lock", group: Group::More, browser: false, fields: &[f("remote", "Dentro de", "Inside", Kind::DriveFolder, true, "YA! Box Cifrado", ""), f("password", "Contraseña", "Password", Kind::Password, true, "", ""), f("password2", "Segunda contraseña (opcional)", "Second password (optional)", Kind::Password, false, "", "")], fixed: &[("filename_encryption", "standard"), ("directory_name_encryption", "true")], es: "Cifra en tu equipo lo que guardas en otra nube: nombres y contenido. Sin la contraseña nadie puede leerlo.", en: "Encrypts on your computer what you keep in another cloud: names and contents. Without the password nobody can read it." },
    Provider { id: "icloud", name: "iCloud Drive", backend: "iclouddrive", color: [0x3A, 0x8D, 0xF5], icon: "cloud", group: Group::More, browser: false, fields: &[f("apple_id", "Apple ID", "Apple ID", Kind::Text, true, "nombre@icloud.com", ""), f("password", "Contraseña", "Password", Kind::Password, true, "", "")], fixed: &[], es: "iCloud Drive (pide el código de verificación de tu Apple ID).", en: "iCloud Drive (asks for your Apple ID's verification code)." },
    Provider { id: "gphotos", name: "Google Fotos", backend: "google photos", color: [0xF2, 0x99, 0x00], icon: "image", group: Group::More, browser: true, fields: &[], fixed: &[], es: "Tus fotos y álbumes de Google Fotos. Inicias sesión en el navegador.", en: "Your Google Photos pictures and albums. You sign in in the web browser." },
    Provider { id: "proton", name: "Proton Drive", backend: "protondrive", color: [0x6D, 0x4A, 0xFF], icon: "shield-check", group: Group::More, browser: false, fields: &[f("username", "Usuario de Proton", "Proton user name", Kind::Text, true, "", ""), f("password", "Contraseña", "Password", Kind::Password, true, "", ""), f("2fa", "Código 2FA (si lo usas)", "2FA code (if you use it)", Kind::Text, false, "", "")], fixed: &[], es: "Proton Drive, cifrado de extremo a extremo.", en: "Proton Drive, end-to-end encrypted." },
    Provider { id: "yandex", name: "Yandex Disk", backend: "yandex", color: [0xFC, 0x3F, 0x1D], icon: "cloud", group: Group::More, browser: true, fields: &[], fixed: &[], es: "Yandex Disk. Inicias sesión en el navegador.", en: "Yandex Disk. You sign in in the web browser." },
    Provider { id: "azureblob", name: "Azure Blob", backend: "azureblob", color: [0x00, 0x78, 0xD4], icon: "database", group: Group::More, browser: false, fields: &[f("account", "Cuenta de almacenamiento", "Storage account", Kind::Text, true, "", ""), f("key", "Clave de acceso", "Access key", Kind::Password, true, "", "")], fixed: &[], es: "Contenedores de Microsoft Azure Blob Storage.", en: "Microsoft Azure Blob Storage containers." },
    Provider { id: "gcs", name: "Google Cloud Storage", backend: "google cloud storage", color: [0x42, 0x85, 0xF4], icon: "database", group: Group::More, browser: true, fields: &[f("project_number", "Número de proyecto", "Project number", Kind::Text, false, "", "")], fixed: &[], es: "Buckets de Google Cloud Storage. Inicias sesión en el navegador.", en: "Google Cloud Storage buckets. You sign in in the web browser." },
    Provider { id: "smb", name: "Carpeta compartida (SMB)", backend: "smb", color: [0x4B, 0x55, 0x63], icon: "server", group: Group::More, browser: false, fields: &[f("host", "Servidor", "Host", Kind::Text, true, "nas.local", ""), USER, f("pass", "Contraseña", "Password", Kind::Password, false, "", ""), f("domain", "Dominio", "Domain", Kind::Text, false, "WORKGROUP", "")], fixed: &[], es: "Una carpeta compartida de Windows o de un NAS (Synology, QNAP…).", en: "A Windows or NAS (Synology, QNAP…) shared folder." },
    Provider { id: "koofr", name: "Koofr", backend: "koofr", color: [0x1D, 0x9B, 0xD1], icon: "cloud", group: Group::More, browser: false, fields: &[f("user", "Correo de Koofr", "Koofr email", Kind::Text, true, "", ""), f("password", "Contraseña de aplicación", "App password", Kind::Password, true, "", "")], fixed: &[("provider", "koofr")], es: "Koofr, con una contraseña de aplicación.", en: "Koofr, with an app password." },
    Provider { id: "jottacloud", name: "Jottacloud", backend: "jottacloud", color: [0x00, 0x82, 0xC9], icon: "cloud", group: Group::More, browser: false, fields: &[], fixed: &[], es: "Jottacloud (te pedirá un código de inicio de sesión de tu cuenta).", en: "Jottacloud (asks for a login token from your account)." },
    Provider { id: "hidrive", name: "HiDrive", backend: "hidrive", color: [0xFF, 0x6A, 0x00], icon: "cloud", group: Group::More, browser: true, fields: &[], fixed: &[], es: "STRATO HiDrive. Inicias sesión en el navegador.", en: "STRATO HiDrive. You sign in in the web browser." },
    Provider { id: "seafile", name: "Seafile", backend: "seafile", color: [0xF0, 0x80, 0x00], icon: "server", group: Group::More, browser: false, fields: &[f("url", "Dirección", "URL", Kind::Text, true, "https://cloud.seafile.com", ""), f("user", "Usuario (correo)", "User (email)", Kind::Text, true, "", ""), f("pass", "Contraseña", "Password", Kind::Password, true, "", "")], fixed: &[], es: "Un servidor Seafile.", en: "A Seafile server." },
    Provider { id: "zoho", name: "Zoho WorkDrive", backend: "zoho", color: [0xE4, 0x25, 0x27], icon: "cloud", group: Group::More, browser: true, fields: &[], fixed: &[], es: "Zoho WorkDrive. Inicias sesión en el navegador.", en: "Zoho WorkDrive. You sign in in the web browser." },
];

impl Provider {
    /// How it is drawn on its tile and its disk's icon: `brand:<id>` for a service with its logo
    /// and colour (brands.rs), else the line icon of its kind.
    pub fn symbol(&self) -> &'static str {
        crate::brands::symbol(self.id).unwrap_or(self.icon)
    }

    /// Its name as shown, in the language in use (the services' own names stay as they are).
    pub fn label(&self) -> &'static str {
        use crate::i18n::t;
        match self.id {
            "local" => t("Carpeta de este equipo", "A folder of this computer"),
            "crypt" => t("Carpeta cifrada", "Encrypted folder"),
            "smb" => t("Carpeta compartida (SMB)", "Shared folder (SMB)"),
            "s3compat" => t("Compatible con S3", "S3 compatible"),
            _ => self.name,
        }
    }
}

pub fn by_id(id: &str) -> Option<&'static Provider> {
    ALL.iter().find(|p| p.id == id)
}

/// The catalogue entry for a kind of storage the engine knows (the first one using it).
pub fn by_backend(backend: &str) -> Option<&'static Provider> {
    ALL.iter().find(|p| p.backend == backend)
}

/// How a disk of this kind of storage is shown: colour and symbol (its letters or a line icon; a
/// neutral grey disk for the rest).
pub fn look(provider: &str, backend: &str) -> ([u8; 3], &'static str) {
    by_id(provider).or_else(|| by_backend(backend)).map(|p| (p.color, p.symbol())).unwrap_or(([0x7A, 0x7A, 0x84], "hard-drive"))
}

/// A friendly name for a kind of storage (the catalogue's, else the engine's own name).
pub fn backend_name(backend: &str) -> String {
    by_backend(backend).map(|p| p.label().to_string()).unwrap_or_else(|| {
        let mut c = backend.chars();
        match c.next() {
            Some(first) => first.to_uppercase().collect::<String>() + c.as_str(),
            None => String::new(),
        }
    })
}

/// A short id for the engine's settings, from a name: «Google Drive» → «google-drive», and a
/// number after it when that one is taken.
pub fn remote_id(name: &str, taken: &[String]) -> String {
    let mut base: String = crate::rename::strip_accents(name)
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    while base.contains("--") {
        base = base.replace("--", "-");
    }
    let base = base.trim_matches('-').to_string();
    let base = if base.is_empty() { "disco".to_string() } else { base };
    let mut id = base.clone();
    let mut n = 2;
    while taken.iter().any(|t| t.eq_ignore_ascii_case(&id)) {
        id = format!("{base}-{n}");
        n += 1;
    }
    id
}

#[cfg(test)]
mod tests {
    #[test]
    fn cloudmounter_services_are_all_here() {
        for b in ["drive", "dropbox", "onedrive", "box", "pcloud", "mega", "s3", "b2", "swift", "webdav", "sftp", "ftp"] {
            assert!(super::by_backend(b).is_some(), "falta {b}");
        }
    }

    #[test]
    fn remote_ids_are_unique() {
        let taken = vec!["google-drive".to_string()];
        assert_eq!(super::remote_id("Google Drive", &taken), "google-drive-2");
        assert_eq!(super::remote_id("Ñandú Fotos", &[]), "nandu-fotos");
    }
}
