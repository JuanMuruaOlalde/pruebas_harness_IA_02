# Mensajes legibles para los errores del dominio

Los errores del dominio (`ErrorDelEdificio` y `MotivoDeConfiguracionInvalida`, en `src/dominio/errores.rs`) solo implementan `Debug`.

Cuando haya una interfaz de usuario que muestre errores, convendrá:
- Implementar `std::fmt::Display` con mensajes en español comprensibles por el usuario
  (por ejemplo: "El ascensor 4 no existe en el edificio", "La planta 8 está fuera del edificio (plantas de -2 a 7)").
- Implementar `std::error::Error` para poder usarlos con `?` y `Box<dyn Error>`.
