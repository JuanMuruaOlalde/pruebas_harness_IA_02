# Refactorización tras programar: mensajes legibles para los errores del dominio

No cambia el comportamiento. Antes y después: 99 tests en verde y `cargo clippy --all-targets` sin warnings.

## 1. `ErrorDeMarcaDeTiempo` pasa a `src/dominio/errores.rs`

**Qué:** el `enum ErrorDeMarcaDeTiempo` y sus implementaciones de `Display` y `Error` se mueven de
`marca_de_tiempo.rs` a `errores.rs`. `marca_de_tiempo.rs` lo importa con `use super::errores::ErrorDeMarcaDeTiempo`.
La reexportación pública `dominio::ErrorDeMarcaDeTiempo` no cambia, así que los tests y los usos externos siguen igual.

**Por qué:**
- Era el único error del dominio fuera de `errores.rs`. Con esta funcionalidad, todos los errores comparten
  convenciones de mensaje, y tenerlos juntos facilita revisarlas y mantenerlas coherentes.
- Las implementaciones de `ErrorDeMarcaDeTiempo` usaban rutas completas (`std::fmt::Display`,
  `std::fmt::Formatter`, `std::error::Error`), mientras que el resto usaba los `use std::fmt;` y
  `use std::error::Error;` del archivo. Al moverlas se unifica el estilo.

## 2. Documentación de las convenciones de los mensajes en la cabecera de `errores.rs`

**Qué:** el comentario `//!` del módulo explica tres cosas:
- que los mensajes están en español y pensados para el usuario,
- que empiezan en mayúscula y sin punto final, salvo `MotivoDeConfiguracionInvalida`, que va en minúscula,
- y por qué `source()` devuelve `None` en los errores que envuelven a otro.

**Por qué:** son decisiones de diseño que no se deducen leyendo cada `impl` por separado. Quien añada un error nuevo
necesita conocerlas para que su mensaje sea coherente con los demás y no repita el mensaje en la cadena de errores.

## 3. Orden de los `use` en `marca_de_tiempo.rs`

**Qué:** primero las bibliotecas externas (`chrono`) y después los módulos propios (`super::…`), separados por una línea en blanco.

**Por qué:** es el orden que siguen el resto de módulos del proyecto (`historico_en_archivo.rs`, `control_de_trafico.rs`).

## Revisado y sin cambios

- Los `match` de `Display` son exhaustivos. Si se añade una variante de error, el compilador obliga a darle un mensaje.
- `ErrorDelControlDeTrafico` delega el mensaje en el error envuelto con `error.fmt(formateador)`, que respeta el formato pedido.
