---
name: programar_codigo
description: Escribir código e implementar nuevas funcionalidades. Se suele utilizar una vez se ha seleccionado una funcionalidad a implementar.
---

No modifiques ni borres tests existentes para que pasen.

Respecto al código-no-de-test ya existente, modifica solo lo necesario para adecuarlo a la funcionalidad que estés implementando. No intentes mejorar otras funcionalidades fuera de la que estás implementando.

Si la carpeta `trabajo/2_en_curso/` está vacia o no existe, es un problema que te impide realizar tu trabajo.
Si la carpeta `trabajo/2_en_curso/` contiene algún archivo `PROBLEMA_*.md`, es un problema que te impide realizar tu trabajo.

Lee el contenido de la carpeta `trabajo/2_en_curso/`.

En el archivo `trabajo/2_en_curso/lista_de_tests.md`, las signaturas marcadas como `- [ ]` están pendientes y las marcadas como `- [x]` están ya implementadas.

Sigue un bucle de trabajo TDD:

1. De entre las signaturas pendientes (`- [ ]`) del archivo `trabajo/2_en_curso/lista_de_tests.md`, escoge la que te parezca más oportuna.

2. Implementa una función de test que tenga esa signatura. Fuera de esa función, en el código-no-de-test, modifica lo mínimo imprescindible para permitir compilar.

3. Ejecuta esa función de test y verifica que ese test falla (RED). Si el test pasa, anótalo en observaciones al fondo de la lista de test y salta al paso 5.

4. Modifica el código-no-de-test para que ese test pase (GREEN).

5. Ejecuta todos los test de la aplicación y verifica que todos pasan (GREEN). Si alguno falla, vuelve al paso 4; si esto se repite más de 10 veces seguidas sin poder avanzar al paso 6, para y reporta un problema.

6. Verifica que `cargo clippy --all-targets` no reporta warnings. Corrige si hay alguno.

7. En el archivo `trabajo/2_en_curso/lista_de_tests.md`, marca como implementada (`- [x]`) la signatura que habias escogido en el paso 1 del bucle.

8. Vuelve al paso 1 y sigue repitiendo el bucle hasta que no haya signaturas pendientes.

nota: El bucle de trabajo describe ir test a test, uno en cada vuelta; pero también se puede trabajar con grupos de varios test en cada vuelta del bucle.

Si a lo largo del bucle de trabajo te das cuenta de que, relacionado con la funcionalidad a implementar, seria conveniente algún test adicional a los que ya están en el archivo `trabajo/2_en_curso/lista_de_tests.md`, añade una nueva signatura al final del mismo.

Si a lo largo del bucle de trabajo te das cuenta de que seria conveniente alguna modificación en cualquier parte del código o alguna nueva funcionalidad, escribe un nuevo archivo en la carpeta `trabajo/0_funcionalidades_y_tareas_pendientes/` y describela en él.

Si tienes cualquier problema que te impida realizar tu trabajo, para de trabajar, crea un archivo `trabajo/2_en_curso/PROBLEMA_al_programar.md` y describe el problema en él.
