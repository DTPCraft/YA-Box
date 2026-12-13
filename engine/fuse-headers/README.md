# Cabeceras de FUSE para macOS

Las cabeceras de la biblioteca FUSE de macFUSE (`fuse.h`, `fuse_common.h`, `fuse_common_compat.h`,
`fuse_compat.h`, `fuse_opt.h`), tomadas de <https://github.com/osxfuse/fuse> (`include/`), con su
licencia: «This program can be distributed under the terms of the GNU LGPLv2».

Solo se usan al compilar el motor en macOS (`engine/build-engine.sh`), para que incluya el montaje
con macFUSE (y FUSE-T) aunque el equipo que compila no los tenga instalados. La biblioteca de
macFUSE no va dentro de YA! Box: el motor la abre al montar, en el Mac de quien la tenga instalada.
