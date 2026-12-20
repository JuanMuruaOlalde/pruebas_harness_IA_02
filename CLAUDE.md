# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Propósito del proyecto

Es una prueba para experimentar y practicar programación en un entorno agéntico.

Vamos a implementar un pequeño simulador de ascensores.


## Comandos habituales

```bash

cargo fmt
cargo clippy
cargo build
cargo run
cargo test

```

- `cargo clippy --all-targets`: revisa también los tests. El bucle automático exige que no haya ningún warning.
- `cargo test <parte_del_nombre>`: ejecuta solo los tests cuyo nombre contiene la parte indicada.


## Arquitectura

Allá donde sea conveniente:
- Implementar una arquitectura Hexagonal (Ports&Adapters).
- Seguir los principios SOLID.
- Seguir la metodología DDD (Domain Driven Design). El glosario de dominio está en el archivo `documentacion/glosario_de_dominio.md`.

### Mapa de la arquitectura actual


## Flujo de trabajo cuando se utiliza skill `programacion_en_bucle_automatico`

Las funcionalidades avanzan por las carpetas de `trabajo/`:

- `0_funcionalidades_y_tareas_pendientes/`: ideas, funcionalidades y tareas pendientes.
- `1_listo_para_implementar/`: la cola de funcionalidades para el bucle automático.
- `2_en_curso/`: la funcionalidad en curso de implementación. Si aparece un `PROBLEMA_*.md`, el bucle se detiene.
- `3_historico/`: las funcionalidades terminadas y los informes `realizado_AAAAMMDDTHHMMSS.md` de cada ejecución del bucle.

El paso de funcionalidades desde la carpeta `trabajo/0_funcionalidades_y_tareas_pendientes/` a `trabajo/1_listo_para_implementar/` la hace el usuario.

La skill `/programacion_en_bucle_automatico` solo se lanza a mano, cuando el usuario la invoca directamente. Pasos de cada vuelta:

1. `evaluar_y_preparar_una_funcionalidad_para_implementarla`
2. El usuario confirma la funcionalidad elegida y su lista de tests.
3. `programar_codigo`
4. `revisar_codigo_y_refactorizar`
5. `cargo fmt`
6. `validar_codigo_y_commitearlo`

Se crea una nueva rama de git en cada lanzamiento. No es conveniente poner demasiadas funcionalidades a implementar en un solo lanzamiento. Fusionar luego esa rama con `main` no es automático, se realiza manualmente.

En `.claude/settings.json`, `git commit` pide confirmación y `git push` está prohibido.

Fuera del flujo de trabajo hay dos skill de análisis: `analizar_codigo_y_determinar_estructura` y `buscar_costuras_y_extraer_interfaces`. Se lanzan a mano, cuando el usuario las invoca directamente. Escriben sus informes en la carpeta `trabajo/analisis/`.

## Límites a respetar

No modificar la carpeta `directrices/`.

No modificar el archivo `documentacion/architecture_decision_record.md`.

No modificar la carpeta `trabajo/0_funcionalidades_y_tareas_pendientes`; excepto para añadir nuevos archivos.

Ignorar totalmente la carpeta `zz - trozos de codigo descartados - guardados por si acaso`. No modificar ni leer su contenido.

## Estilo al escribir código

Dedicar atención a la nomenclatura. Poner nombres descriptivos, aunque resulten largos. El código se ha de poder leer con facilidad y quedando claro qué representa cada variable, función, estructura,...

Identificadores, nombres de tests, comentarios y mensajes van en español. Los identificadores y nombres de tests se escriben sin tildes ni eñes. Ejemplos: `anio`, `Miercoles`.



