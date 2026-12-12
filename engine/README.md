# El motor de YA! Box

`rclone/` es una copia del código fuente de [rclone](https://github.com/rclone/rclone)
(versión `v1.76.1`, la de `rclone/VERSION`), licencia MIT (`rclone/COPYING`). YA! Box lo usa tal cual:
no hay cambios en el código de rclone.

`build-engine.sh` lo compila como `yabox-engine` en `bin/<sistema>-<procesador>/`:

```sh
engine/build-engine.sh                    # para este equipo
engine/build-engine.sh linux arm64        # para otro sistema y procesador
engine/build-engine.sh darwin universal   # macOS: Apple Silicon e Intel en un solo programa
```

En Windows, `build-engine.ps1` (lo llama el script del instalador). Hace falta Go 1.26 o posterior.

YA! Box arranca el motor en segundo plano (`yabox-engine rcd`, el control remoto de rclone) y le
habla solo en este equipo, con una contraseña nueva en cada arranque. Las llamadas que usa:
`config/*` (conexiones), `mount/*` (montar y expulsar), `operations/*` (listar, copiar, mover,
borrar, huellas, enlaces, espacio), `sync/bisync`, `sync/sync` y `sync/copy` (sincronizar),
`operations/check` (comparar) y `core/stats` (actividad).

## Actualizar rclone

1. Copia el código de la versión nueva en `rclone/` (por ejemplo
   `git clone --depth 1 --branch v1.77.0 https://github.com/rclone/rclone`, sin su carpeta `.git`).
2. Compila el motor (`engine/build-engine.sh`) y prueba YA! Box con
   `YABox --selftest-full <carpeta vacía>`.
3. Si `rclone/go.mod` pide una versión de Go más nueva, actualízala en tu equipo; GitHub la lee del
   propio `go.mod`.
