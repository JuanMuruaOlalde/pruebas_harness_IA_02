# Decisiones de arquitectura - ADR (Architecture Decision Record)

## Base sobre la que comenzar

El marco habitual de trabajo es utilizar Rust como lenguaje de programación principal y, allá donde sea conveniente:
- Implementar una arquitectura Hexagonal (Ports&Adapters).
- Seguir los principios SOLID.
- Seguir la metodología DDD (Domain Driven Design).


## Usar `egui` y `eframe` para el interfaz gráfico de usuario

[https://crates.io/crates/egui](https://crates.io/crates/egui)

[https://crates.io/crates/eframe](https://crates.io/crates/eframe)

`egui` se ha acordado usarlo porque es sencillo de utilizar y está bien documentado. Por ahora, es suficiente para nuestros propósitos. Como se va a hacer una aplicación de escritorio, `eframe` se encarga de las ventanas.

Fecha del acuerdo: 2026-12-20

Otras alternativas que se evaluaron: iced, Tauri, Yew

## Usar `chrono` para manejo de fechas y horas

[https://crates.io/crates/chrono](https://crates.io/crates/chrono)

Es una de las bibliotecas más utilizadas. Facilita la localización del programa a distintos usos horarios.

Fecha del acuerdo: 2026-12-21

Otras alternativas que se evaluaron:
- Time: es más sencilla que chrono, pero no cubre tan bien distintos usos horarios.
- Implementar manualmente las funciones de fecha/hora que necesitamos: Por ahora no son necesarios distintos usos horarios y seria factible.  Pero `chrono` es tan común que se ha pensado que seria mejor usar algo "estandar" para el manejo de fechas/horas.
