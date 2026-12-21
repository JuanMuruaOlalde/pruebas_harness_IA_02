# Directrices de seguridad

- En el sistema gestor de versiones NO se guardan (commit) secretos (credenciales, contraseñas, tokens de acceso a APIs, etc.)

- La introducción de nuevas dependencias de paquetes o bibliotecas de terceros (en Rust, poner una nueva dependencia en `Cargo.toml`), necesita autorización explícita. Todas esas autorizaciones han de quedar registradas en el archivo `documentacion/architecture_decision_record.md`

- En Rust, todos los bloques de código `unsafe` han de llevar el correspondiente comentario `// SAFETY: ...` explicando por qué es correcto.