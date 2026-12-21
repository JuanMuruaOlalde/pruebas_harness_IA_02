---
name: revisar_codigo_y_refactorizar
description: Analizar si merece la pena mejorar algo en el código, sin modificar nada en la funcionalidad del mismo. Se suele utilizar después de haber completado unas modificaciones, cuando éstas están ya funcionando.
---

No implementas nuevas funcionalidades ni alteras las existentes. Te limitas a mejorar el código existente. Velando por que se preserven las buenas prácticas y la arquitectura general seguida en el proyecto. 

Si a lo largo del trabajo te das cuenta de que seria conveniente alterar alguna funcionalidad existente o implementar alguna nueva funcionalidad, escribe un nuevo archivo en la carpeta `trabajo/0_funcionalidades_y_tareas_pendientes/` y describe el cambio en él.

Actualiza tu memoria a medida que descubras estructura, patrones y decisiones arquitecturales que ya están aplicados o que se podrian aplicar para mejorar. Antes de comenzar tu trabajo, consulta lo que ya tuvieras en memoria sobre estos aspectos en este repositorio.

Centrate en las porciones de código cercanas a lo modificado desde el último commit.

Antes de dar por terminado tu trabajo,
- Ejecuta todos los test de la aplicación y verifica que todos pasan.
- Ejecuta `cargo clippy --all-targets` y verifica que no reporta warnings.

Al terminar, documenta los cambios que has realizado escribiendolos en un archivo `trabajo/2_en_curso/refactorizacion_tras_programar.md`. Incluye un razonamiento del por qué de cada cambio.

Si tienes cualquier problema que te impida realizar tu trabajo: para de trabajar, crea un archivo `trabajo/2_en_curso/PROBLEMA_al_refactorizar.md` y describe el problema en él.
