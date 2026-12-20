---
name: programacion_en_bucle_automatico
description: Lanza un bucle agéntico para implementar las funcionalidades o realizar las tareas indicadas en la carpeta `trabajo/1_listo_para_implementar`
disable-model-invocation: true
---

# Instrucciones

## Antes de empezar

- Si la carpeta `trabajo/2_en_curso/` tiene contenido, resume lo que contiene (sobre todo si hay un `PROBLEMA_*.md`), avisa y termina.

- Si hay cambios sin commitear fuera de las carpetas `trabajo/0_funcionalidades_y_tareas_pendientes/` o `trabajo/1_listo_para_implementar/`, avisa y termina. 

- Si la carpeta `trabajo/1_listo_para_implementar/` está vacía, avisa y termina.

- Abre una nueva rama (`git checkout -b trabajo_del_bucle_automatico`). Si la rama ya existe, avisa y termina.

## Una vuelta del bucle

1. Usa skill `/evaluar_y_preparar_una_funcionalidad_para_implementarla`.

2. Muestra al usuario la funcionalidad escogida y el contenido de los archivos `trabajo/2_en_curso/lista_de_tests.md` y `trabajo/2_en_curso/lista_de_requisitos_y_casos_de_uso.md`. Avisale si es necesaria alguna nueva dependencia, para que la incluya manualmente en el archivo `documentacion/architecture_decision_record.md`. Pregúntale si quiere continuar y espera confirmación antes de seguir el bucle. Si no lo confirma, detente y recuérdale que la funcionalidad sigue en `trabajo/2_en_curso/`, para que la ajuste o la devuelva a `trabajo/1_listo_para_implementar/`.

3. Usa skill `/programar_codigo`.

4. Usa skill `/revisar_codigo_y_refactorizar`.

5. Ejecuta `cargo fmt`.

6. Lanza un subagente que use skill `/validar_codigo_y_commitearlo`.

Después de cada paso, muestra al usuario un resumen de lo ocurrido; si en la carpeta `trabajo/2_en_curso/` aparece algún archivo `PROBLEMA_*.md`, detente.

Si la validación del paso 6 termina bien y quedan archivos en `trabajo/1_listo_para_implementar/`, empieza otra vuelta desde el paso 1.

## Al terminar

Esta sección solo se aplica si se ha iniciado al menos una vuelta del bucle.

Tanto si vacías la cola como si te detienes por algún problema o porque el usuario no confirme, escribe un archivo `trabajo/3_historico/realizado_AAAAMMDDTHHMMSS.md` (donde AAAAMMDDTHHMMSS es un timestamp en formato ISO con el año, mes, dia, hora, minuto y segundo); en ese archivo detalla el trabajo realizado, por cada vuelta: 
- qué se implementó, 
- las signaturas de los tests añadidos, 
- el hash y el mensaje del commit.
En caso de haber tenido algún problema, incluye descripción de esos problemas al final del archivo.

Después de escribir el archivo, commitea solo ese archivo en el sistema de gestión de versiones.
