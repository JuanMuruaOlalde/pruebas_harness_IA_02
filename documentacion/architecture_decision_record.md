# Decisiones de arquitectura - ADR (Architecture Decision Record)

## Base sobre la que comenzar

El marco habitual de trabajo es utilizar Rust como lenguaje de programación principal y, allá donde sea conveniente:
- Implementar una arquitectura Hexagonal (Ports&Adapters).
- Seguir los principios SOLID.
- Seguir la metodología DDD (Domain Driven Design).


## Usar `egui` para el interfaz gráfico de usuario

[https://crates.io/crates/egui](https://crates.io/crates/egui)

Se ha acordado usarlo porque es sencillo de utilizar y está bien documentado. Por ahora, es suficiente para nuestros propósitos.

Fecha del acuerdo: 2026-12-20

Otras alternativas que se evaluaron: iced, Tauri, Yew
