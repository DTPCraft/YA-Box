# Cómo montan las nubes las apps de referencia (y qué hace YA! Box)

Lo que se pudo comprobar de CloudMounter, ExpanDrive, Folia Files y las demás, y cómo lo resuelve
YA! Box en cada sistema sin pedir que se instale nada de otros.

## Lo observado

| App | Cómo aparece cada nube en el Mac | Qué necesita | De dónde sale |
| --- | --- | --- | --- |
| **CloudMounter** 4.18 | Cada nube es un «dominio» de **File Provider**: sale por separado en **Ubicaciones** del Finder, como Dropbox u OneDrive | Nada que instalar; la app va firmada con una cuenta de desarrollador de Apple (Developer ID y un perfil de aprovisionamiento) | Su paquete, instalado en este Mac: `PlugIns/MountProvider.appex` (punto de extensión `com.apple.fileprovider-nonui`), `PlugIns/CMFinderSync.appex` (Finder Sync, para los menús e insignias del Finder) y `embedded.provisionprofile` |
| **ExpanDrive** | «Cada nube aparece como un sistema de archivos de red» | Nada que instalar en el Mac | Su web (expandrive.com) |
| **RcloneView**, Mountain Duck (modo clásico) | Montaje con macFUSE o FUSE-T | macFUSE o FUSE-T | Su documentación pública |
| **Folia Files** | — | — | No está instalada en este Mac y no se encontró documentación técnica pública; queda por comprobar |

Las apps que no piden claves al conectar (CloudMounter, ExpanDrive) llevan dentro **sus propias
claves**, registradas una vez por su empresa en Google, Microsoft, Dropbox, Box… (y, en Google,
verificadas por Google). YA! Box hace lo mismo: ver «Para que nadie tenga que poner claves» en
[IDENTIDAD-ANTE-LOS-SERVICIOS.md](IDENTIDAD-ANTE-LOS-SERVICIOS.md).

## Lo que hace YA! Box

### Mac

1. **Sin instalar nada (de serie):** el NFS que trae el Mac, como el «sistema de archivos de red» de
   ExpanDrive. El motor de YA! Box sirve cada nube solo en este equipo y el Mac la monta.
   - Cada disco se monta **con su propio nombre** («Google Drive», «Box»…), no como «localhost».
   - El Finder **no puede dejar sus archivos** (`.DS_Store`, `._…`) en las nubes: algunas los rechazan
     (Dropbox) y llenaban de errores la sincronización.
   - El Finder los agrupa bajo el servidor de red de este equipo en la barra lateral.
2. **Con macFUSE (opcional, gratuito):** cada nube es un disco local propio, con su icono, por
   separado en **Ubicaciones**. **Discos ▸ Instalar macFUSE** lo descarga; **Discos ▸ Montar con**
   elige.
3. **Como CloudMounter (File Provider), siguiente paso:** cada nube por separado en Ubicaciones, sin
   instalar nada. Hace falta firmar YA! Box con la cuenta de desarrollador de Apple (Apple Developer
   Program, de pago anual): el Mac no carga extensiones File Provider sin esa firma. Con la cuenta,
   YA! Box añade su extensión (un dominio por disco, que lee y escribe a través del mismo motor) y la
   firma en GitHub con el certificado guardado en los secretos del repositorio.

### Windows

Las unidades con letra necesitan **WinFsp** (gratuito; el instalador de YA! Box lo ofrece), como
RcloneView o Mountain Duck. Sin instalar nada, Windows también puede montar por WebDAV (su cliente
«WebClient»), pero es lento y limita el tamaño de los archivos; queda como alternativa.

### Linux

FUSE es parte del sistema (el paquete `fuse3`, que el .deb pide).

## Cómo comprobarlo

`YABox --selftest-full <carpeta>` monta una carpeta de prueba, lee, escribe y expulsa;
`YABOX_TEST_MOUNT=nfs YABox --selftest-full <carpeta>` lo hace con el NFS del Mac (sin macFUSE) y
comprueba el nombre del disco y que el Finder no pueda dejar `.DS_Store`.
