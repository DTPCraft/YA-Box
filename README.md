# YA! Box

Tus nubes como discos de este equipo, y las herramientas para ordenarlas. YA! Box monta Google
Drive, OneDrive, Box, Dropbox y el resto de servicios que ofrece CloudMounter (y muchos más) como
discos locales que cualquier programa puede usar; compara y sincroniza carpetas en dos vías, busca
duplicados entre todos tus discos, renombra archivos en masa e indexa su contenido para encontrar
cualquier cosa al instante. Funciona en macOS, Windows y Linux, con el aspecto de la familia YA!
(YA! Font, YA! Design), a la manera de Pixelmator Pro. Escrito en Rust (eframe/egui); su motor es
[rclone](https://rclone.org), compilado desde su propio código fuente, que viaja con el proyecto en
`engine/rclone`.

## Servicios

| Grupo | Servicios |
| --- | --- |
| Los de CloudMounter | Google Drive, Dropbox, OneDrive (personal y de empresa, SharePoint), Box, pCloud, MEGA, Amazon S3, Backblaze B2, OpenStack Swift, WebDAV (Nextcloud, ownCloud…), SFTP y FTP/FTPS |
| Compatibles con S3 | Wasabi, DigitalOcean Spaces, Cloudflare R2, MinIO, IDrive e2, Scaleway, Linode, Synology C2… |
| Más con YA! Box | iCloud Drive, Google Fotos, Proton Drive, Yandex Disk, Azure Blob, Google Cloud Storage, carpetas compartidas SMB (NAS), Koofr, Jottacloud, HiDrive, Seafile, Zoho WorkDrive, carpetas de este equipo y **carpetas cifradas** (cifra en tu equipo lo que guardas en otra nube) |
| Todos los del motor | más de 70: «Añadir nube ▸ Todos los servicios del motor» arma el formulario con las opciones de cada uno |

Los servicios que inician sesión en el navegador (Google, Microsoft, Box, Dropbox, pCloud…) abren tu
navegador: YA! Box nunca ve tu contraseña. Las conexiones se guardan en este equipo (`yabox.conf`).

## Cómo se montan los discos

| Sistema | Cómo | Qué hace falta |
| --- | --- | --- |
| macOS | con el NFS que trae el Mac (aparece en el Finder) o, si lo tienes, con macFUSE o FUSE-T (en `/Volumes`) | nada |
| Windows | como una unidad (letra automática o la que elijas), local o de red | WinFsp, gratuito: el instalador lo ofrece |
| Linux | con FUSE, en `~/YA! Box/<disco>` | el paquete `fuse3` (el .deb lo pide) |

Con la caché **Completa** (la de serie) el disco se comporta como uno local: cualquier programa abre,
edita y guarda en el sitio; lo que se usa se guarda en este equipo y se sube en segundo plano. Al
cerrar la ventana los discos siguen montados (se puede cambiar en Ajustes) y **Montar los discos al
iniciar sesión** los monta solo al entrar en tu cuenta.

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
| macOS 11 o posterior | `YA-Box-<versión>-macOS.dmg` | Apple Silicon e Intel en una sola app |
| Windows 10 y 11 (64 bits) | `YA-Box-<versión>-Windows-Setup.exe` | x64 y ARM64; ofrece instalar WinFsp |
| Linux (Debian, Ubuntu y derivados) | `yabox_<versión>_all.deb` | amd64 y arm64 |

GitHub los crea en cada envío (ver [SUBIR-A-GITHUB.md](SUBIR-A-GITHUB.md)). Para crearlos en un
ordenador, con el código descargado, en la carpeta del proyecto (el resultado queda en
`target/dist`):

| Sistema | Qué hace falta | Orden |
| --- | --- | --- |
| macOS | Rust, Go y las herramientas de Xcode (`xcode-select --install`) | `packaging/macos/build-dmg.sh` |
| Windows | Rust, Go, Visual Studio Build Tools con «Desarrollo para el escritorio con C++» y las herramientas de ARM64, e Inno Setup 6.3 o posterior (el script lo instala si falta) | `powershell -ExecutionPolicy Bypass -File packaging\windows\build-installer.ps1` |
| Linux | Rust, Go y `sudo apt install gcc-aarch64-linux-gnu` (o `gcc-x86-64-linux-gnu` en un equipo ARM) | `packaging/linux/build-deb.sh` |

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
| Discos montados | `~/YA! Box/<disco>` (NFS) o `/Volumes` (macFUSE) | letras de unidad | `~/YA! Box/<disco>` |

`YABOX_HOME` lleva todo a otra carpeta (pruebas, copia portátil).

## Seguridad

El motor solo atiende en este equipo (127.0.0.1), con un usuario y una contraseña nuevos en cada
arranque que YA! Box le pasa por su entorno, nunca en su línea de órdenes. Las contraseñas de los
servicios se guardan ofuscadas en `yabox.conf` y los accesos de los que inician sesión en el
navegador, como los da cada servicio. Las carpetas cifradas cifran nombres y contenido en tu
equipo antes de subirlos.

## El motor (rclone)

`engine/rclone` es una copia del código fuente de rclone (versión en `engine/rclone/VERSION`)
tomada de <https://github.com/rclone/rclone>. YA! Box lo compila como `yabox-engine`
(`engine/build-engine.sh`) y lo lleva junto a su programa; ver [engine/README.md](engine/README.md)
para actualizarlo.

## Estructura

| Carpeta o archivo | Qué hay |
| --- | --- |
| `src/app.rs`, `src/shell.rs` | el estado de la app y la ventana (barra, tira de discos, tarjetas) |
| `src/ui_*.rs` | cada modo: discos, explorar, sincronizar, duplicados, renombrar, índice, añadir nube, ajustes |
| `src/engine.rs` | arranca el motor y habla con él |
| `src/mounts.rs` | cómo se monta en cada sistema |
| `src/index.rs`, `src/textx.rs` | el índice y el texto de los documentos |
| `src/dupes.rs`, `src/rename.rs`, `src/syncpairs.rs` | duplicados, renombrado y sincronización |
| `src/providers.rs` | el catálogo de servicios |
| `src/theme.rs`, `src/icons.rs` | el aspecto de la familia YA! y los iconos |
| `engine/` | el motor: el código de rclone y el script que lo compila |
| `assets/` | el icono de la app (`yabox-icon.svg`, y `icons-app` para los instaladores) y los iconos de la interfaz |
| `packaging/`, `.github/workflows/build.yml` | los instaladores y la compilación automática en GitHub |

## Licencias

rclone es software libre con licencia MIT (`engine/rclone/COPYING`); los iconos de la interfaz son
de [Lucide](https://lucide.dev) (licencia ISC, `assets/icons/LICENSE-lucide.txt`) más algunos propios
dibujados con el mismo trazo. YA! Box muestra las dos en **Ajustes ▸ Licencias**. La licencia de
YA! Box la elige su autor antes de publicar el repositorio. Los nombres de los servicios son de sus
dueños; YA! Box no usa sus logotipos.
