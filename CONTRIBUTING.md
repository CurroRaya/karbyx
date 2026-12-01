# Cómo contribuir a Karbyx

¡Gracias por querer mejorar Karbyx! Cualquier ayuda cuenta: informar de un
fallo, proponer una idea, mejorar la documentación o enviar código.

## Informar de un fallo o proponer una idea

Abre un *issue* en GitHub, salvo los problemas de seguridad, que van en privado
([SECURITY.md](SECURITY.md)). Para los fallos, incluye:

- Versión de macOS y cómo lanzas Karbyx.
- Pasos para reproducirlo y qué esperabas que pasara.
- Si es del chat: qué servidor y modelo usas, y su contexto. No pegues tu clave.
- Si es de un servidor MCP o una habilidad: cuál es y el error que enseña su panel.
  Quita antes las claves.
- Si es de rendimiento, la salida de `KARBYX_PROFILE=1 karbyx-app`.

## Enviar cambios

1. Haz un *fork* del repositorio y crea una rama para tu cambio.
2. Asegúrate de que todo pasa antes de abrir el *pull request*:

   ```bash
   cargo fmt --all
   scripts/check.sh   # formato, clippy sin avisos y todos los tests
   ```

3. Si tocas la interfaz, adjunta una captura. Puedes generarla sin permisos
   especiales con `KARBYX_SCREENSHOT=/tmp/karbyx.png cargo run --release -p karbyx-app`
   (en el README hay más ayudas de desarrollo).
4. Abre el *pull request* explicando qué cambia y por qué. GitHub ejecuta también
   `check.sh` en varios Mac (Apple Silicon e Intel) y comprueba la versión mínima
   de Rust.

### Convenciones

- Comentarios, mensajes de commit y textos de la interfaz en **español**. Los
  *issues* y *pull requests* pueden ser en inglés.
- Si un cambio se nota al usarlo, actualiza el README; si afecta a lo que resume
  `README.en.md` (pasos, permisos, qué sale del Mac), también ese.
- Cada archivo `.rs` empieza con la cabecera de licencia:

  ```rust
  // SPDX-License-Identifier: GPL-3.0-or-later
  // Copyright (C) 2026 Francisco José Raya García (Curro) y los colaboradores de Karbyx
  ```

- Un test que necesite puertos, Python o crear un sandbox empieza con
  `if skip(&[Needs::…])`: donde no se pueda, se salta y lo dice. `check.sh` no
  deja saltarse ninguno.
- Lo que note quien la usa se apunta en [CHANGELOG.md](CHANGELOG.md).
- Los cambios de comportamiento llevan tests; si algo no se puede testear
  automáticamente, explica en el PR cómo lo has probado.

## Licencia de las contribuciones

Karbyx se publica bajo la licencia **GPL-3.0 o posterior**. Al enviar una
contribución aceptas que se distribuya bajo esa misma licencia. Así, todas las
mejoras siguen siendo libres para todo el mundo: nadie puede publicar una
versión modificada de Karbyx sin compartir también su código.
