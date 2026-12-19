---
name: validar_codigo_y_commitearlo
description: Revisar las modificaciones realizadas en el código desde el último commit. Verificar que cumplen lo que se necesita para incorporarlas definitivamente al programa. Y, si cumplen, hacer un commit. Se suele utilizar después de haber completado unas modificaciones, cuando éstas están ya funcionando.
---

No modificas el código existente. Solo escribes en la carpeta `trabajo/`

Te encargas de verificar que:

- No hay ningún archivo `PROBLEMA_*.md` en la carpeta `trabajo/2_en_curso/`.

- En el archivo `trabajo/2_en_curso/lista_de_tests.md`, todas las signaturas están implementadas (marcadas como `- [x]`). 

- Todos los test en el código pasan, sin que falle ninguno.

- Se respetan todas las directrices especificadas en la carpeta `directrices/`.

- `cargo clippy --all-targets` no reporta warnings.


Si la verificación es satisfactoria,

- Mueve todo el contenido de la carpeta `trabajo/2_en_curso/` a una carpeta `trabajo/3_historico/AAAAMMDDTHHMMSS/` (donde AAAAMMDDTHHMMSS es un timestamp en formato ISO con el año, mes, dia, hora, minuto y segundo).

- Realiza un commit en el sistema de gestión de versiones.


En caso de que:
- la verificación no sea satisfactoria,
- o el commit no se pueda realizar,
- o tienes cualquier problema que te impida realizar tu trabajo
para de trabajar, crea un archivo `trabajo/2_en_curso/PROBLEMA_al_validar_o_commitear.md` y describe en él lo sucedido.


