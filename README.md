# YA! Box

Tus nubes como discos de este equipo, y las herramientas para ordenarlas. YA! Box monta Google
Drive, OneDrive, Box, Dropbox y el resto de servicios que ofrece CloudMounter (y muchos más) como
discos locales que cualquier programa puede usar: aparecen en la barra lateral del Finder o del
Explorador, en el Escritorio con el icono de su servicio y en las ventanas Abrir y Guardar de todas
las apps. Compara y sincroniza carpetas en dos vías, busca duplicados entre todos tus discos,
renombra archivos en masa e indexa su contenido para encontrar cualquier cosa al instante. Funciona
en macOS, Windows y Linux, y en Android, iPhone y iPad (sin discos, que esos sistemas no dejan
añadir, pero con todo lo demás), en 25 idiomas y con el aspecto de la familia YA! (YA! Font, YA!
Design), a la manera de Pixelmator Pro. Escrito en Rust (eframe/egui); su motor está hecho con el
código libre de [rclone](https://rclone.org) (licencia MIT), que viaja con el proyecto en
`engine/rclone`. Ante los servicios y en toda la app, el nombre es siempre YA! Box.

## Servicios

| Grupo | Servicios |
| --- | --- |
| Los de CloudMounter | Google Drive, Dropbox, OneDrive (personal y de empresa, SharePoint), Box, pCloud, MEGA, Amazon S3, Backblaze B2, OpenStack Swift, WebDAV (Nextcloud, ownCloud…), SFTP y FTP/FTPS |
| Compatibles con S3 | Wasabi, DigitalOcean Spaces, Cloudflare R2, MinIO, IDrive e2, Scaleway, Linode, Synology C2… |
| Más con YA! Box | iCloud Drive, Google Fotos, Proton Drive, Yandex Disk, Azure Blob, Google Cloud Storage, carpetas compartidas SMB (NAS), Koofr, Jottacloud, HiDrive, Seafile, Zoho WorkDrive, carpetas de este equipo y **carpetas cifradas** (cifra en tu equipo lo que guardas en otra nube) |
| Todos los del motor | más de 70: «Añadir nube ▸ Todos los servicios del motor» arma el formulario con las opciones de cada uno |

Los servicios que inician sesión en el navegador (Google, Microsoft, Box, Dropbox, pCloud…) abren
**una sola pestaña** de tu navegador: YA! Box nunca ve tu contraseña. Si la página del servicio da un
error (como el AADSTS165000 de Microsoft), **Reintentar** la cierra y abre una nueva y limpia, y
**Copiar enlace** permite usar otro navegador. Las conexiones se guardan en este equipo
(`yabox.conf`).

## Identidad ante los servicios

Cada página de inicio de sesión dice **«YA! Box»** cuando YA! Box usa sus propias claves en ese
servicio (Google ya no acepta otras). **Mientras no las tenga, el servicio muestra el nombre del
motor libre que YA! Box lleva dentro**: las claves no se pueden inventar, las da cada servicio al
registrar la app con tu cuenta. Se consiguen gratis registrando YA! Box una vez en la consola de
cada servicio: [IDENTIDAD-ANTE-LOS-SERVICIOS.md](IDENTIDAD-ANTE-LOS-SERVICIOS.md) lo explica paso a
paso, y el asistente de **Añadir nube** las pide antes del primer inicio de sesión en cada servicio
(con los tres pasos, la dirección de vuelta y el botón **Abrir consola**). Se guardan en **Ayuda ▸
Identidad de YA! Box…** o, para que los instaladores las lleven dentro, en los secretos del
repositorio de GitHub; los discos ya conectados pasan a ellas con **Discos ▸ Volver a iniciar
sesión**. Además, cada petición del motor lleva el nombre
«YA! Box/versión» y la página que aparece al terminar de iniciar sesión es la de YA! Box.

## Cómo se montan los discos

| Sistema | Cómo | Dónde aparecen | Qué hace falta |
| --- | --- | --- | --- |
| macOS | con **macFUSE** (o FUSE-T): cada nube es un disco local propio, con su nombre (su carpeta está en `~/YA! Box/<disco>`) | cada una por separado en **Ubicaciones** de la barra lateral del Finder, en el Escritorio con su icono y en Abrir y Guardar de todas las apps | macFUSE, gratuito: **Discos ▸ Instalar macFUSE** |
| macOS sin macFUSE | con el NFS que trae el Mac, en `~/YA! Box/<disco>` | todas juntas como un servidor de red («localhost») | nada |
| Windows | como unidad (letra automática o la que elijas), local o de red | en **Este equipo** con el icono y el nombre del servicio, cada una en la sección **Nubes** del panel de navegación del Explorador, un acceso en el Escritorio y en Abrir y Guardar | WinFsp, gratuito: el instalador lo ofrece |
| Linux | con FUSE, en `~/YA! Box/<disco>` | cada una con su marcador en la barra lateral del gestor de archivos (GNOME Archivos y los demás GTK) y un lanzador con su icono en el Escritorio | el paquete `fuse3` (el .deb lo pide) |

El Finder no deja a las apps crear secciones propias en su barra lateral: cada nube aparece por
separado en **Ubicaciones**, donde también ponen las suyas CloudMounter, Dropbox o OneDrive. Sin
macFUSE, cada disco se monta con su propio nombre y el Finder no puede dejar sus archivos
(`.DS_Store`) en las nubes. Cómo lo hacen CloudMounter, ExpanDrive y las demás, y el siguiente paso
(File Provider, como CloudMounter): [COMO-MONTAN-OTRAS-APPS.md](COMO-MONTAN-OTRAS-APPS.md).

**Sincronizar** nunca copia ni compara los archivos que el Finder y Windows dejan en cada carpeta
(`.DS_Store`, `._…`, `Thumbs.db`, `desktop.ini`): algunos servicios los rechazan (Dropbox) y uno
solo detenía toda la sincronización en dos vías.

**Los iconos de los discos** dicen de qué servicio es cada uno, como en CloudMounter: un disco con
la forma de los de cada sistema (un disco externo en el Mac, la unidad de Windows 11, el disco de
GNOME), con el cuerpo del color del servicio (o de aluminio bajo los logotipos de varios colores) y
el logotipo del servicio grande en su cara (Google Drive, OneDrive, Dropbox, Box, pCloud, MEGA,
Amazon S3, Backblaze, OpenStack, iCloud, Google Fotos, Azure; los demás, sus iniciales; WebDAV,
SFTP, FTP y las carpetas, el icono de su tipo). Están en su versión clara u oscura según el tema del
sistema; si el tema cambia, los iconos del Explorador y del Escritorio cambian con él (en el Mac, al
volver a montar). Las tarjetas y listas de la app usan los mismos logotipos. `YABox --disk-icons
<carpeta>` los dibuja todos para revisarlos.

**Clic derecho sobre un disco** (en sus tarjetas y en la lista de discos): montar o expulsar,
abrirlo en el Finder o el Explorador, explorarlo, indexarlo, buscar duplicados solo en él,
renombrar sus archivos, copiar su ruta, volver a iniciar sesión, ver su información y quitarlo.

En el Mac, **Discos ▸ Montar con** elige entre Automático (macFUSE si está; si no, el NFS del Mac),
Como disco local (macFUSE) o Como servidor (NFS del Mac). Con la caché **Completa** (la de serie) el disco se comporta como uno local: cualquier
programa abre, edita y guarda en el sitio; lo que se usa se guarda en este equipo y se sube en
segundo plano. Al cerrar la ventana los discos siguen montados y **Montar al iniciar sesión** los
monta solo al entrar en tu cuenta (las dos cosas, en **Discos** o en la tarjeta «Escritorio y
arranque»).

## Menús y paneles

Todos los comandos y opciones están en la barra de menús, cada uno en un solo sitio: **Archivo**
(añadir nubes, carpetas y carpetas cifradas, importar), **Edición**, **Discos** (montar, expulsar,
abrir, volver a iniciar sesión, quitar, montar con…, escritorio y arranque), **Herramientas**
(duplicados, comparar, sincronizar, renombrar, índice), **Visualización** (modos, paneles,
apariencia, idioma), **Ventana** y **Ayuda** (guía de identidad, licencias, acerca de). En macOS es
la barra de menús del Mac; en Windows y Linux, la de la ventana. El botón de la izquierda de la barra
superior muestra u oculta los paneles y su chevron elige cuáles, como en YA! Design.

## Idiomas

Los 25 de YA! Font, elegidos igual (**Ajustes ▸ Idioma**, cada uno con su nombre): English,
Español, Français, Deutsch, Italiano, Português (Brasil), Nederlands, Svenska, Dansk, Norsk bokmål,
Suomi, Polski, Čeština, Türkçe, Română, Magyar, Ελληνικά, Русский, Українська, Bahasa Indonesia,
Tiếng Việt, 简体中文, 繁體中文, 日本語 y 한국어. Al empezar usa el del sistema. Las traducciones están en
`assets/i18n/<código>.json` (del texto en español a su traducción; `strings.json` es la lista de
textos).

## Modos

| Modo | Para qué |
| --- | --- |
| **Discos** | Cada nube con su espacio usado y libre, montar y expulsar, dónde y cómo se monta (letra o carpeta, caché, solo lectura, montar al iniciar), su índice y su conexión. |
| **Explorar** | Los archivos de cada nube, esté montada o no: subir, descargar, nueva carpeta, renombrar, eliminar, enlace público y **copiar o mover a otra nube** de nube a nube. |
| **Sincronizar** | Pares de carpetas (de cualquier nube o de este equipo): **comparar** (solo en A, solo en B, distintos, iguales) y **sincronizar en dos vías**, como espejo o copiando lo nuevo; conflictos resueltos como elijas y modo simulación. |
| **Duplicados** | Busca archivos repetidos en uno o varios discos a la vez (también entre nubes): mismo contenido (por huella), mismo nombre y tamaño o mismo nombre; marca cuál conservar con una regla y quita o aparta el resto. |
| **Renombrar** | Reglas en orden (reemplazar texto o patrón, añadir, numerar, mayúsculas, quitar caracteres, fecha, extensión, limpiar) con vista previa, conflictos marcados y deshacer. |
| **Índice** | Busca al instante en todos tus discos, montados o no y sin conexión, por nombre, carpeta o **contenido** de los documentos (txt, md, Word, PowerPoint, Excel, LibreOffice, RTF, código). |

La búsqueda de la barra superior busca en todos los discos.

## Compilar

Requiere Rust 1.85 o posterior y, para el motor, Go 1.26 o posterior.

```sh
engine/build-engine.sh             # el motor (rclone) para este equipo, en engine/bin
cargo run --release                # YA! Box
cargo run -- --selftest            # arranca el motor, dice cómo monta y lo para
cargo run -- --selftest-full prueba   # todo de verdad con carpetas de este equipo
cargo run -- --make-demo demo      # carpetas de ejemplo; YABOX_HOME=demo/home las usa
cargo run -- --screenshot a.png    # abre, dibuja, guarda una captura y sale
cargo run -- --version
cargo test
```

`--selftest-full <carpeta vacía>` conecta una carpeta como disco, la indexa (con el texto de los
documentos), busca duplicados, renombra y deshace, compara y sincroniza dos carpetas en las dos
direcciones, monta el disco, lee y escribe por él y lo expulsa. Todo queda dentro de esa carpeta.

## Instaladores

Hay **un instalador por sistema, universal**: lleva dentro YA! Box y su motor compilados para los
dos procesadores de ese sistema y, al instalarse, usa los del equipo.

| Sistema | Instalador | Lleva |
| --- | --- | --- |
| macOS 13 o posterior | `YA-Box-<versión>-<build>-macOS.dmg` | Apple Silicon e Intel en una sola app |
| Windows 10 y 11 (64 bits) | `YA-Box-<versión>-<build>-Windows-Setup.exe` | x64 y ARM64; ofrece instalar WinFsp |
| Linux (Debian, Ubuntu y derivados) | `YA-Box-<versión>-<build>-Linux.deb` | amd64 y arm64 |
| Android 8 o posterior | `YA-Box-<versión>-<build>-Android.apk` | ARM64 y x64, con el motor dentro |
| iPhone y iPad con iOS/iPadOS 15 o posterior | `YA-Box-<versión>-<build>-iOS.ipa` | ARM64, con el motor dentro de la app; firma ad hoc (se instala con AltStore, Sideloadly o Xcode; la App Store pide la cuenta de desarrollador de Apple) |

### Versión y build

YA! Box empieza en la **versión 1.0, en Alfa**. El «Acerca de» muestra la versión y, entre
paréntesis, la build: **Versión 1.0 (Build A20261229-1)**. La build es la letra de la etapa
(**A** Alfa, **B** Beta, **R** Release candidate, **F** versión final), la fecha de la compilación
(año 2026, mes 12, día 29) y, tras el guion, cuál de ese día es (1, 2, 3…).

- La versión es la de `Cargo.toml` (`version = "1.0.0"`) y la etapa, su línea `stage = "A"`.
- `build.txt` guarda la build; `packaging/next-build.sh` cuenta la siguiente (la fecha de hoy y uno
  más si ya hubo otra hoy). `build.rs` la mete en el programa; `YABox --version` la dice.
- GitHub compila con `build.txt` tal cual: sus instaladores llevan la misma build que la app
  instalada en el Mac, también en sus nombres (`YA-Box-1.0-A20261229-1-macOS.dmg`).
- Al terminar cada ronda, `packaging/macos/install-app.sh` cuenta la build siguiente, compila YA! Box
  para este Mac y la instala en **Aplicaciones**, archivo por archivo sobre la que había.

GitHub los crea en cada envío (ver [SUBIR-A-GITHUB.md](SUBIR-A-GITHUB.md)). Para crearlos en un
ordenador, con el código descargado, en la carpeta del proyecto (el resultado queda en
`target/dist`):

| Sistema | Qué hace falta | Orden |
| --- | --- | --- |
| macOS | Rust, Go y las herramientas de Xcode (`xcode-select --install`) | `packaging/macos/build-dmg.sh` |
| Windows | Rust, Go, Visual Studio Build Tools con «Desarrollo para el escritorio con C++» y las herramientas de ARM64, e Inno Setup 6.3 o posterior (el script lo instala si falta) | `powershell -ExecutionPolicy Bypass -File packaging\windows\build-installer.ps1` |
| Linux | Rust, Go y `sudo apt install gcc-aarch64-linux-gnu` (o `gcc-x86-64-linux-gnu` en un equipo ARM) | `packaging/linux/build-deb.sh` |
| Android | Rust, Go, el SDK y el NDK de Android (Android Studio) y Java para firmar | `packaging/android/build-apk.sh` |
| iPhone y iPad | un Mac con Xcode, Rust y Go | `packaging/ios/build-ipa.sh` (y `packaging/ios/check-ipa.sh` para comprobarlo) |

En Android el motor va como un programa más del paquete (`libyaboxengine.so`); en iPhone y iPad,
que no dejan a una app arrancar programas, va como biblioteca dentro de la app
(`engine/build-engine.sh ios`). En los dos, las descargas van a la carpeta de YA! Box que muestra la
app Archivos.

Cada script compila primero YA! Box y su motor para los dos procesadores; con `--no-build`
(`-NoBuild` en Windows) usa los ya compilados. Para comprobar un instalador:
`packaging/macos/check-dmg.sh`, `sudo packaging/linux/check-deb.sh` o
`packaging\windows\check-installer.ps1` (lo instalan, miran que el programa y el motor sean los del
procesador del equipo, que YA! Box arranque y que su motor responda).

Los instaladores aún no van firmados con un certificado de Apple o de Microsoft: la primera vez,
en macOS abre **Ajustes del Sistema ▸ Privacidad y seguridad ▸ Abrir igualmente**, y en Windows
pulsa **Más información ▸ Ejecutar de todas formas**.

## Dónde guarda las cosas

| | macOS | Windows | Linux |
| --- | --- | --- | --- |
| Ajustes, conexiones e índice | `~/Library/Application Support/YA! Box` | `%APPDATA%\YA! Box` | `~/.local/share/YA! Box` |
| Caché de los discos y registro del motor | `~/Library/Caches/YA! Box` | `%LOCALAPPDATA%\YA! Box\Cache` | `~/.cache/yabox` |
| Discos montados | `/Volumes` (macFUSE) o `~/YA! Box/<disco>` (NFS) | letras de unidad | `~/YA! Box/<disco>` |

En iPhone y iPad todo queda dentro de la app (las descargas, en su carpeta Documentos, que la app
Archivos muestra como «YA! Box»); en Android, en el almacenamiento de la app (las descargas, en
`Android/data/app.yabox/files`). `YABOX_HOME` lleva todo a otra carpeta (pruebas, copia portátil).

## Seguridad

El motor solo atiende en este equipo (127.0.0.1), con un usuario y una contraseña nuevos en cada
arranque que YA! Box le pasa por su entorno, nunca en su línea de órdenes. Las contraseñas de los
servicios se guardan ofuscadas en `yabox.conf` y los accesos de los que inician sesión en el
navegador, como los da cada servicio. Las carpetas cifradas cifran nombres y contenido en tu
equipo antes de subirlos.

## El motor (rclone)

`engine/rclone` es una copia del código fuente de rclone (versión en `engine/rclone/VERSION`)
tomada de <https://github.com/rclone/rclone>, con la página de fin de inicio de sesión cambiada a la
de YA! Box (`lib/oauthutil/oauthutil.go`). YA! Box lo compila como `yabox-engine`
(`engine/build-engine.sh`) y lo lleva junto a su programa; ver [engine/README.md](engine/README.md)
para actualizarlo.

## Estructura

| Carpeta o archivo | Qué hay |
| --- | --- |
| `src/lib.rs`, `src/main.rs` | la app entera es una biblioteca: el programa de escritorio, el de iPhone y iPad y el paquete de Android (`mobile/`) la comparten |
| `src/app.rs`, `src/shell.rs` | el estado de la app y la ventana (barra superior con el drawer, paneles, tarjetas) |
| `src/menus.rs` | la barra de menús (la del Mac y la de la ventana) y sus atajos |
| `src/ui_*.rs` | cada modo: discos, explorar, sincronizar, duplicados, renombrar, índice, añadir nube, ajustes |
| `src/engine.rs` | arranca el motor y habla con él (en iPhone y iPad, dentro de la app) |
| `src/mounts.rs`, `src/desktop.rs` | cómo se monta en cada sistema; los iconos de cada disco en el Escritorio y en el Explorador |
| `src/identity.rs` | las claves de YA! Box en cada servicio |
| `src/i18n.rs`, `assets/i18n/` | los 25 idiomas |
| `src/index.rs`, `src/textx.rs` | el índice y el texto de los documentos |
| `src/dupes.rs`, `src/rename.rs`, `src/syncpairs.rs` | duplicados, renombrado y sincronización |
| `src/providers.rs` | el catálogo de servicios |
| `src/theme.rs`, `src/icons.rs` | el aspecto de la familia YA! y los iconos |
| `engine/` | el motor: el código de rclone, las cabeceras de FUSE y el script que lo compila |
| `assets/` | el dibujo del icono y el logotipo de la persona (`yabox-drawing.svg`, `yabox-logo.svg`), el icono compuesto (`yabox-icon.svg`), los iconos de la interfaz y las traducciones |
| `assets/icons-app/` | el icono en todos los tamaños de cada sistema, hechos con `YABox --write-icons`: Linux de 16 a 1024 px y SVG; Windows `.ico` con los 15 tamaños del Explorador (16 a 256, de 100 a 400 %); Mac `.icns` (16 a 512 puntos, 1× y 2×) y `YABox.icon`, el icono por capas del que macOS e iOS 26 sacan sus versiones oscura, tintada y transparente; y la versión oscura (`yabox-dark-*`) que usa la ventana con la apariencia oscura. Android lleva en `mobile/res` el icono adaptable con su capa monocroma (iconos temáticos claros y oscuros) |
| `mobile/` | el paquete de Android (con su icono en `mobile/res`) |
| `packaging/`, `.github/workflows/build.yml` | los instaladores (macOS, Windows, Linux, Android, iOS) y la compilación automática en GitHub |

## Licencias

rclone es software libre con licencia MIT (`engine/rclone/COPYING`); los iconos de la interfaz son
de [Lucide](https://lucide.dev) (licencia ISC, `assets/icons/LICENSE-lucide.txt`) más algunos propios
dibujados con el mismo trazo; las cabeceras de FUSE de `engine/fuse-headers` son LGPL 2.1. YA! Box
las muestra en **Ayuda ▸ Licencias de terceros…**. La licencia de YA! Box la elige su autor. Los
nombres y logotipos de los servicios son marcas de sus dueños: YA! Box los muestra solo para
identificar con qué servicio está conectado cada disco (`src/brands.rs`).
