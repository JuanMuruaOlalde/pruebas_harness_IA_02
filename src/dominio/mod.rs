//! Modelo de dominio de la simulación: edificio, plantas y ascensores.

pub mod ascensor;
pub mod control_de_trafico;
pub mod edificio;
pub mod errores;
pub mod identificadores;
pub mod marca_de_tiempo;
pub mod movimiento;
pub mod puertos;

pub use ascensor::{Ascensor, SentidoDeMovimiento};
pub use control_de_trafico::ControlDeTrafico;
pub use edificio::Edificio;
pub use errores::{
    ErrorDelControlDeTrafico, ErrorDelEdificio, ErrorDelHistorico, MotivoDeConfiguracionInvalida,
};
pub use identificadores::{IdentificadorDeAscensor, IdentificadorDePlanta};
pub use marca_de_tiempo::{DiaDeLaSemana, ErrorDeMarcaDeTiempo, FranjaHoraria, MarcaDeTiempoUtc};
pub use movimiento::{MotivoDeMovimiento, Movimiento};
pub use puertos::{HistoricoDeMovimientos, Reloj};
