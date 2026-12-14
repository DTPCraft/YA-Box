//! Each service's look on its disk icon and its tile: the disk's body in the service's corporate
//! colour (MEGA red, Dropbox blue, Google Drive green, AWS orange…) and the service's logo in white
//! on it (the person chose to show the logos, as CloudMounter does: they tell the services apart at
//! a glance). The services without a logo here show their initials; the kinds of storage that
//! aren't a brand (WebDAV, SFTP, a folder…) their line icon.

/// What the badge or the disk shows.
pub enum Logo {
    /// SVG elements drawn in a 100 × 100 box. `BODY` stands for the disk's colour (the parts of a
    /// white logo cut out in it).
    Svg(&'static str),
    /// Initials, white, in the system's bold font.
    Letters(&'static str),
    /// A line icon of assets/icons, white.
    Glyph(&'static str),
}

pub struct Brand {
    /// The disk's body: the service's corporate colour.
    pub body: [u8; 3],
    pub logo: Logo,
}

// The logos in white (their facets in lighter and darker white, as the services' own one-colour
// versions).
const GOOGLE_DRIVE: &str = r##"<g transform="translate(6.35 11)" fill="#ffffff"><path d="m6.6 66.85 3.85 6.65c.8 1.4 1.95 2.5 3.3 3.3l13.75-23.8h-27.5c0 1.55.4 3.1 1.2 4.5z" fill-opacity="0.78"/><path d="m43.65 25-13.75-23.8c-1.35.8-2.5 1.9-3.3 3.3l-25.4 44a9.06 9.06 0 0 0 -1.2 4.5h27.5z"/><path d="m73.55 76.8c1.35-.8 2.5-1.9 3.3-3.3l1.6-2.75 7.65-13.25c.8-1.4 1.2-2.95 1.2-4.5h-27.502l5.852 11.5z" fill-opacity="0.78"/><path d="m43.65 25 13.75-23.8c-1.35-.8-2.9-1.2-4.5-1.2h-18.5c-1.6 0-3.15.45-4.5 1.2z" fill-opacity="0.78"/><path d="m59.8 53h-32.3l-13.75 23.8c1.35.8 2.9 1.2 4.5 1.2h50.8c1.6 0 3.15-.45 4.5-1.2z" fill-opacity="0.9"/><path d="m73.4 26.5-12.7-22c-.8-1.4-1.95-2.5-3.3-3.3l-13.75 23.8 16.15 28h27.45c0-1.55-.4-3.1-1.2-4.5z" fill-opacity="0.95"/></g>"##;

const DROPBOX: &str = r##"<path transform="translate(8 8) scale(3.5)" d="M6 1.807L0 5.629l6 3.822 6.001-3.822L6 1.807zM18 1.807l-6 3.822 6 3.822 6-3.822-6-3.822zM0 13.274l6 3.822 6.001-3.822L6 9.452l-6 3.822zM18 9.452l-6 3.822 6 3.822 6-3.822-6-3.822zM6 18.371l6.001 3.822 6-3.822-6-3.822L6 18.371z" fill="#ffffff"/>"##;

const ONEDRIVE: &str = r##"<g fill="#ffffff"><circle cx="60" cy="43" r="21"/><circle cx="34" cy="55" r="16"/><circle cx="80" cy="58" r="14"/><rect x="18" y="56" width="66" height="22" rx="11"/></g>"##;

const BOX: &str = r##"<g transform="translate(4 4) scale(0.92)" fill="none" stroke="#ffffff" stroke-width="9.5" stroke-linecap="round" stroke-linejoin="round"><path d="M14 24 V70"/><circle cx="28" cy="57" r="13"/><circle cx="58" cy="57" r="13"/><path d="M79 45 L95 69 M95 45 L79 69"/></g>"##;

const PCLOUD: &str = r##"<g fill="#ffffff"><circle cx="56" cy="44" r="22"/><circle cx="33" cy="56" r="16"/><circle cx="78" cy="58" r="14"/><rect x="18" y="56" width="66" height="22" rx="11"/></g><g fill="none" stroke="BODY" stroke-width="6" stroke-linecap="round"><path d="M45 48 V74"/><circle cx="54" cy="55" r="8"/></g>"##;

const MEGA: &str = r##"<circle cx="50" cy="50" r="40" fill="#ffffff"/><path d="M31 66 V36 L50 55 L69 36 V66" fill="none" stroke="BODY" stroke-width="9" stroke-linecap="round" stroke-linejoin="round"/>"##;

const S3: &str = r##"<path d="M18 30 L29 80 Q50 90 71 80 L82 30 Z" fill="#ffffff"/><ellipse cx="50" cy="30" rx="32" ry="10" fill="#ffffff"/><ellipse cx="50" cy="30" rx="22" ry="5" fill="BODY" fill-opacity="0.55"/><path d="M27 70 Q50 78 73 70" fill="none" stroke="BODY" stroke-width="3.5" stroke-opacity="0.5"/>"##;

const BACKBLAZE: &str = r##"<path d="M52 8 C57 27 75 36 75 59 C75 77 64 90 50 90 C36 90 25 78 25 62 C25 47 34 40 40 29 C43 39 46 44 50 47 C55 36 57 22 52 8 Z" fill="#ffffff"/><path d="M50 58 C54 66 60 70 60 77 C60 84 55 88 50 88 C45 88 40 84 40 77 C40 71 45 67 50 58 Z" fill="BODY"/>"##;

const OPENSTACK: &str = r##"<g fill="#ffffff"><path d="M14 26 Q14 14 26 14 H74 Q86 14 86 26 V40 H68 V32 H32 V40 H14 Z"/><path d="M14 60 H32 V68 H68 V60 H86 V74 Q86 86 74 86 H26 Q14 86 14 74 Z"/><rect x="14" y="45" width="18" height="10" rx="2"/><rect x="68" y="45" width="18" height="10" rx="2"/></g>"##;

const ICLOUD: &str = r##"<path d="M28 74 H74 A16 16 0 0 0 76 42 A22 22 0 0 0 34 40 A17 17 0 0 0 28 74 Z" fill="#ffffff"/>"##;

const GOOGLE_PHOTOS: &str = r##"<g fill="#ffffff"><path d="M50 50 L50 12 A19 19 0 0 0 50 50 Z"/><path d="M50 50 L50 12 A19 19 0 0 0 50 50 Z" fill-opacity="0.82" transform="rotate(90 50 50)"/><path d="M50 50 L50 12 A19 19 0 0 0 50 50 Z" transform="rotate(180 50 50)"/><path d="M50 50 L50 12 A19 19 0 0 0 50 50 Z" fill-opacity="0.82" transform="rotate(270 50 50)"/></g>"##;

const AZURE: &str = r##"<path d="M37 14 H59 L33 86 H11 Z" fill="#ffffff"/><path d="M59 14 L89 86 H60 L52 64 H40 Z" fill="#ffffff" fill-opacity="0.8"/>"##;

/// A service's look, by its id in providers.rs (with its colour there for the rest).
pub fn brand(id: &str) -> Option<Brand> {
    let b = |body: [u8; 3], logo: Logo| Some(Brand { body, logo });
    match id {
        "gdrive" => b([0x1F, 0xA4, 0x63], Logo::Svg(GOOGLE_DRIVE)),
        "dropbox" => b([0x00, 0x61, 0xFE], Logo::Svg(DROPBOX)),
        "onedrive" => b([0x00, 0x78, 0xD4], Logo::Svg(ONEDRIVE)),
        "box" => b([0x00, 0x61, 0xD5], Logo::Svg(BOX)),
        "pcloud" => b([0x17, 0xBE, 0xD0], Logo::Svg(PCLOUD)),
        "mega" => b([0xD9, 0x27, 0x2E], Logo::Svg(MEGA)),
        "s3" => b([0xFF, 0x99, 0x00], Logo::Svg(S3)),
        "b2" => b([0xE2, 0x1E, 0x29], Logo::Svg(BACKBLAZE)),
        "swift" => b([0xDA, 0x1A, 0x32], Logo::Svg(OPENSTACK)),
        "icloud" => b([0x3A, 0x8D, 0xF5], Logo::Svg(ICLOUD)),
        "gphotos" => b([0xEA, 0x43, 0x35], Logo::Svg(GOOGLE_PHOTOS)),
        "azureblob" => b([0x00, 0x78, 0xD4], Logo::Svg(AZURE)),
        "proton" => b([0x6D, 0x4A, 0xFF], Logo::Letters("Pr")),
        "yandex" => b([0xFC, 0x3F, 0x1D], Logo::Letters("Я")),
        "gcs" => b([0x42, 0x85, 0xF4], Logo::Letters("GCS")),
        "koofr" => b([0x1D, 0x9B, 0xD1], Logo::Letters("Ko")),
        "jottacloud" => b([0x00, 0x82, 0xC9], Logo::Letters("Jo")),
        "hidrive" => b([0xFF, 0x6A, 0x00], Logo::Letters("Hi")),
        "seafile" => b([0xF0, 0x80, 0x00], Logo::Letters("Sf")),
        "zoho" => b([0xE4, 0x25, 0x27], Logo::Letters("Zo")),
        "s3compat" => b([0x6E, 0x56, 0xCF], Logo::Glyph("database")),
        _ => None,
    }
}

/// The symbol a provider is drawn with (`brand:<id>` when it has a look here).
pub fn symbol(id: &str) -> Option<&'static str> {
    Some(match id {
        "gdrive" => "brand:gdrive",
        "dropbox" => "brand:dropbox",
        "onedrive" => "brand:onedrive",
        "box" => "brand:box",
        "pcloud" => "brand:pcloud",
        "mega" => "brand:mega",
        "s3" => "brand:s3",
        "b2" => "brand:b2",
        "swift" => "brand:swift",
        "icloud" => "brand:icloud",
        "gphotos" => "brand:gphotos",
        "azureblob" => "brand:azureblob",
        "proton" => "brand:proton",
        "yandex" => "brand:yandex",
        "gcs" => "brand:gcs",
        "koofr" => "brand:koofr",
        "jottacloud" => "brand:jottacloud",
        "hidrive" => "brand:hidrive",
        "seafile" => "brand:seafile",
        "zoho" => "brand:zoho",
        "s3compat" => "brand:s3compat",
        _ => return None,
    })
}
