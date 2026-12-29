# YA! Box en GitHub con GitHub Desktop

La carpeta `app` (dentro de *Documentos ▸ Craft Anything ▸ YA! Box*) es el repositorio de Git de
YA! Box, publicado en GitHub como **DTPCraft/YA-Box**. Estas instrucciones usan la app **GitHub
Desktop**; sus botones aparecen aquí con su nombre en inglés y su traducción.

**Qué se sube.** El código de YA! Box, el código de rclone (`engine/rclone`, unos 47 MB), los iconos,
las traducciones, el README, las guías y los instaladores (`packaging`, `mobile` y el flujo
`.github/workflows/build.yml`). El archivo
`.gitignore` deja fuera `target` (las compilaciones), `engine/bin` (los motores ya compilados),
`.tools` (Go y sus descargas), las capturas de las pruebas y los archivos `.DS_Store`. Nada de fuera
de `app` se sube (los registros de Craft Anything tampoco).

## 1. Publicarlo por primera vez (ya hecho)

YA! Box ya está publicado (el primer cambio, «Inicio»). Si alguna vez hubiera que hacerlo en otro
equipo:

1. Abre GitHub Desktop y elige **File ▸ Add Local Repository…** (añadir repositorio local).
2. Elige la carpeta `app` y pulsa **Add Repository**. Si GitHub Desktop no lo muestra, comprueba que
   eliges la carpeta `app` (la que tiene `Cargo.toml`), no la de Craft Anything que la contiene.
3. En **Changes** (cambios) verás todos los archivos. Abajo a la izquierda escribe un resumen, por
   ejemplo `YA! Box 0.1.0`, y pulsa **Commit to main** (guardar el cambio).
4. Pulsa **Publish repository** (publicar). Como nombre escribe `YA-Box` y, en **Organization**,
   elige la misma cuenta que YA! Font y YA! Design (**DTPCraft**). Deja marcado **Keep this code
   private** si aún no quieres que sea público. Pulsa **Publish Repository**.

## 2. Publicar cambios

Cuando YA! Box cambie (por ejemplo, después de una ronda en Craft Anything):

1. En **Changes** verás los archivos modificados.
2. Escribe un resumen corto del cambio y pulsa **Commit to main**.
3. Pulsa **Push origin** (enviarlo a GitHub). Se compila de nuevo solo.

## 3. Las compilaciones automáticas

Cada vez que envías cambios, GitHub compila YA! Box y su motor con el flujo **Compilar** y crea **un
instalador universal por sistema**: cada uno lleva las dos versiones de su sistema e instala la del
procesador del equipo.

| Trabajo | Instalador | Para |
| --- | --- | --- |
| macOS (Apple Silicon e Intel) · .dmg | `YA-Box-<versión>-<build>-macOS.dmg` | los Mac con macOS 13 o posterior |
| Windows (x64 y ARM64) · instalador | `YA-Box-<versión>-<build>-Windows-Setup.exe` | PC con Windows 10 u 11 de 64 bits, Intel, AMD o ARM |
| Linux (x64 y ARM64) · .deb | `YA-Box-<versión>-<build>-Linux.deb` | Debian, Ubuntu y derivados, en PC o en ARM |
| Android (ARM64 y x64) · .apk | `YA-Box-<versión>-<build>-Android.apk` | teléfonos y tabletas con Android 8 o posterior |
| iPhone y iPad · .ipa | `YA-Box-<versión>-<build>-iOS.ipa` | iPhone y iPad con iOS/iPadOS 15 o posterior (firma ad hoc: se instala con AltStore, Sideloadly o Xcode) |

Por ejemplo `YA-Box-1.0-A20261229-1-macOS.dmg`. La **build** es la de `build.txt`: la letra de la
etapa (**A** Alfa, **B** Beta, **R** Release candidate, **F** versión final), la fecha en que se
compiló (año, mes y día) y, tras el guion, cuál del día es. Es la misma de la app instalada en tu
Mac al terminar cada ronda, así que el «Acerca de» de los instaladores de GitHub dice lo mismo:
**Versión 1.0 (Build A20261229-1)**.

Cada trabajo también **prueba su instalador**: lo instala y comprueba que YA! Box y su motor arrancan
(el de iPhone y iPad comprueba el paquete: procesador, motor dentro, versión, iconos y firma; el de
Android, que lleve la app y el motor para los dos procesadores). Las pruebas del código (`cargo
test`) van dentro del trabajo de Linux, sin una tarea aparte.

**Secretos del repositorio** (**Settings ▸ Secrets and variables ▸ Actions ▸ New repository
secret**), todos opcionales:

- `YABOX_GOOGLE_CLIENT_ID`, `YABOX_GOOGLE_CLIENT_SECRET`, `YABOX_MICROSOFT_CLIENT_ID`… las claves de
  YA! Box en cada servicio, para que los instaladores las lleven dentro y las páginas de inicio de
  sesión digan «YA! Box». La lista completa y cómo conseguirlas:
  [IDENTIDAD-ANTE-LOS-SERVICIOS.md](IDENTIDAD-ANTE-LOS-SERVICIOS.md).
- `ANDROID_KEYSTORE_BASE64` y `ANDROID_KEYSTORE_PASSWORD`: una clave de firma permanente para el
  .apk (la necesita Google Play y permite actualizar sin desinstalar). Sin ellos, cada compilación
  firma con una clave de prueba nueva.

1. En la página del repositorio, abre la pestaña **Actions**.
2. Pulsa la ejecución más reciente de **Compilar**. La primera tarda bastante (compila también rclone);
   las siguientes, menos, porque GitHub guarda lo ya compilado.
3. Al acabar, el apartado **Artifacts** tiene un archivo por sistema. Cada uno es un .zip con el
   instalador dentro.
4. Para compilar sin enviar nada nuevo: **Actions ▸ Compilar ▸ Run workflow**.

Si algún sistema sale en rojo, copia el mensaje de error y pídeme que lo arregle.

**Si el repositorio es privado:** GitHub da 2.000 minutos de compilación gratis al mes y los minutos
en Mac cuentan diez veces. En un repositorio **público** las compilaciones son gratuitas.

## 4. Publicar una versión con los instaladores

Los **Artifacts** solo se descargan con tu cuenta y caducan. Para dejar los instaladores en la página
del repositorio (**Releases**), con su número de versión:

1. La versión está en `Cargo.toml` (la línea `version = "1.0.0"`; YA! Box la muestra como `1.0`) y
   la etapa, en su línea `stage = "A"` (A Alfa, B Beta, R Release candidate, F final). Para
   cambiarlas, pídemelo; luego publícalo: **Commit to main ▸ Push origin**.
2. En GitHub Desktop, abre la pestaña **History** (historial), haz clic derecho en ese cambio y elige
   **Create Tag…**. Escribe la versión con una `v` delante, por ejemplo `v1.0.0`, y pulsa
   **Create Tag**.
3. Pulsa **Push origin**: envía la etiqueta.

GitHub compila todo y, si todo sale bien, crea la versión **YA! Box 1.0 (Build A20261229-1)** en
**Releases** con los instaladores y `SHA256SUMS.txt`.

## Actualizar rclone

El motor es la copia de rclone de `engine/rclone`. Para pasar a una versión nueva, pídemelo: se
copia el código de esa versión, se vuelve a compilar el motor y se prueba con
`YABox --selftest-full`.

## Problemas frecuentes

- **Windows: «Falta WinFsp»**: el instalador ofrece descargarlo; si no se pudo, usa **Discos ▸
  Instalar WinFsp** (también en la tarjeta «Cómo se montan» del modo Discos).
- **Linux: no monta**: instala FUSE con `sudo apt install fuse3`.
- **macOS: el disco aparece como «localhost»**: es el NFS del Mac. Instala macFUSE (**Discos ▸
  Instalar macFUSE**) y el disco aparece en **Ubicaciones** del Finder, en el Escritorio con el icono
  de su servicio y en Abrir y Guardar de todas las apps (**Discos ▸ Montar con ▸ Automático** o
  **Como disco local**).
- **Microsoft: AADSTS165000 al iniciar sesión**: cierra esa pestaña y pulsa **Reintentar** en YA! Box
  (abre una sola pestaña nueva). Más en [IDENTIDAD-ANTE-LOS-SERVICIOS.md](IDENTIDAD-ANTE-LOS-SERVICIOS.md).
- **Google: no deja conectar**: YA! Box necesita su propia clave de Google
  ([IDENTIDAD-ANTE-LOS-SERVICIOS.md](IDENTIDAD-ANTE-LOS-SERVICIOS.md)).
- **Archivos de más de 100 MB**: GitHub los rechaza. YA! Box no tiene ninguno; si aparece alguno,
  probablemente se coló algo de `target` o de `engine/bin`.
