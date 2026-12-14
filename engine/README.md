# El motor de YA! Box

`rclone/` es una copia del código fuente de [rclone](https://github.com/rclone/rclone)
(versión `v1.76.1`, la de `rclone/VERSION`), licencia MIT (`rclone/COPYING`). YA! Box lo usa tal cual
salvo en estos puntos:

- La página que el navegador muestra al terminar de iniciar sesión en un servicio es la de YA! Box
  (`rclone/lib/oauthutil/oauthutil.go`, `DefaultAuthResponseTemplate`), para que en ningún sitio
  aparezca otro nombre.
- Montaje con el NFS del Mac (`rclone/cmd/nfsmount/nfsmount.go` y `rclone/cmd/serve/nfs/`): con un
  nombre de volumen, el disco se monta por ese nombre (`localhost:/<nombre>`, que el servidor acepta
  como su raíz), así el Finder lo muestra como «Google Drive» y no como «localhost»; y el servidor no
  deja crear ni reescribir los archivos que el Finder y Windows dejan en cada carpeta (`.DS_Store`,
  `._…`, `Thumbs.db`, `desktop.ini`), que algunas nubes rechazan.

`build-engine.sh` lo compila como `yabox-engine` en `bin/<sistema>-<procesador>/`:

```sh
engine/build-engine.sh                    # para este equipo
engine/build-engine.sh linux arm64        # para otro sistema y procesador
engine/build-engine.sh darwin universal   # macOS: Apple Silicon e Intel en un solo programa
engine/build-engine.sh android arm64      # Android (arm64 o amd64), con el NDK de Android
engine/build-engine.sh ios                # iPhone y iPad: una biblioteca para meter en la app
```

En Windows, `build-engine.ps1` (lo llama el script del instalador). Hace falta Go 1.26 o posterior.

- **macOS:** con las cabeceras de FUSE (`fuse-headers/`, LGPL 2.1, o las de macFUSE si está instalado)
  el motor incluye el montaje con macFUSE y FUSE-T (`cmount`), con el que cada disco es un disco
  local en `/Volumes` y aparece en Ubicaciones del Finder; sin macFUSE en el equipo monta con el NFS
  del Mac.
- **Android:** el motor es un programa llamado como una biblioteca,
  `bin/android/<arm64-v8a|x86_64>/libyaboxengine.so`, para que Android lo instale donde una app puede
  arrancar programas; se compila con el compilador del NDK (para que la búsqueda de nombres y los
  certificados de Android funcionen).
- **iPhone y iPad:** iOS no deja a una app arrancar programas, así que el motor es la biblioteca de C
  de rclone (`librclone`), `bin/ios-arm64/libyaboxengine.a`, que `build.rs` enlaza dentro de YA! Box y
  `src/engine.rs` llama directamente con las mismas peticiones.

YA! Box arranca el motor en segundo plano (`yabox-engine rcd`, el control remoto de rclone) y le
habla solo en este equipo, con una contraseña nueva en cada arranque; cada petición a los servicios
lleva el nombre «YA! Box/versión». Las llamadas que usa: `config/*` (conexiones e inicio de sesión),
`mount/*` (montar y expulsar), `operations/*` (listar, copiar, mover, borrar, huellas, enlaces,
espacio), `sync/bisync`, `sync/sync` y `sync/copy` (sincronizar), `operations/check` (comparar) y
`core/stats` (actividad).

## Actualizar rclone

1. Copia el código de la versión nueva en `rclone/` (por ejemplo
   `git clone --depth 1 --branch v1.77.0 https://github.com/rclone/rclone`, sin su carpeta `.git`).
2. Vuelve a poner los cambios de YA! Box de la lista de arriba (la página de
   `oauthutil.go` y los del NFS); los anteriores están en el historial de Git.
3. Compila el motor (`engine/build-engine.sh`) y prueba YA! Box con
   `YABox --selftest-full <carpeta vacía>`.
4. Si `rclone/go.mod` pide una versión de Go más nueva, actualízala en tu equipo; GitHub la lee del
   propio `go.mod`.
