//! Modelo de dominio de la simulación: edificio, plantas y ascensores.

pub mod ascensor;
pub mod edificio;
pub mod errores;
pub mod identificadores;

pub use ascensor::{Ascensor, SentidoDeMovimiento};
pub use edificio::Edificio;
pub use errores::{ErrorDelEdificio, MotivoDeConfiguracionInvalida};
pub use identificadores::{IdentificadorDeAscensor, IdentificadorDePlanta};
