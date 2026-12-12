# YA! Box en GitHub con GitHub Desktop

La carpeta `app` (dentro de *Documentos ▸ Craft Anything ▸ el-proyecto-se-llamara-ya*) ya es un
repositorio de Git, todavía sin publicar. Estas instrucciones usan la app **GitHub Desktop**; sus
botones aparecen aquí con su nombre en inglés y su traducción.

**Qué se sube.** El código de YA! Box, el código de rclone (`engine/rclone`, unos 47 MB), los iconos,
el README y los instaladores (`packaging` y el flujo `.github/workflows/build.yml`). El archivo
`.gitignore` deja fuera `target` (las compilaciones), `engine/bin` (los motores ya compilados),
`.tools` (Go y sus descargas), las capturas de las pruebas y los archivos `.DS_Store`. Nada de fuera
de `app` se sube (los registros de Craft Anything tampoco).

## 1. Publicarlo por primera vez

1. Abre GitHub Desktop y elige **File ▸ Add Local Repository…** (añadir repositorio local).
2. Elige la carpeta `app` y pulsa **Add Repository**.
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
| macOS (Apple Silicon e Intel) · .dmg | `YA-Box-<versión>-macOS.dmg` | los Mac con macOS 11 o posterior |
| Windows (x64 y ARM64) · instalador | `YA-Box-<versión>-Windows-Setup.exe` | PC con Windows 10 u 11 de 64 bits, Intel, AMD o ARM |
| Linux (x64 y ARM64) · .deb | `yabox_<versión>_all.deb` | Debian, Ubuntu y derivados, en PC o en ARM |

Cada trabajo también **prueba su instalador**: lo instala y comprueba que YA! Box y su motor arrancan.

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

1. Cambia la versión en `Cargo.toml` (la línea `version = "0.1.0"`, por ejemplo a `0.2.0`) y
   publícalo: **Commit to main ▸ Push origin**.
2. En GitHub Desktop, abre la pestaña **History** (historial), haz clic derecho en ese cambio y elige
   **Create Tag…**. Escribe la versión con una `v` delante, por ejemplo `v0.2.0`, y pulsa
   **Create Tag**.
3. Pulsa **Push origin**: envía la etiqueta.

GitHub compila todo y, si todo sale bien, crea la versión **YA! Box 0.2.0** en **Releases** con los
instaladores y `SHA256SUMS.txt`.

## Actualizar rclone

El motor es la copia de rclone de `engine/rclone`. Para pasar a una versión nueva, pídemelo: se
copia el código de esa versión, se vuelve a compilar el motor y se prueba con
`YABox --selftest-full`.

## Problemas frecuentes

- **Windows: «Falta WinFsp»**: el instalador ofrece descargarlo; si no se pudo, YA! Box lo indica en
  **Ajustes ▸ Discos** con un botón para descargarlo.
- **Linux: no monta**: instala FUSE con `sudo apt install fuse3`.
- **macOS: el disco aparece como «localhost»**: es el NFS del Mac; con macFUSE instalado y
  **Ajustes ▸ Discos ▸ Montar con ▸ macFUSE**, aparece en `/Volumes` con su nombre.
- **Archivos de más de 100 MB**: GitHub los rechaza. YA! Box no tiene ninguno; si aparece alguno,
  probablemente se coló algo de `target` o de `engine/bin`.
