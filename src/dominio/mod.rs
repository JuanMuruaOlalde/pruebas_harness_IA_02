//! Modelo de dominio de la simulación: edificio, plantas y ascensores.

pub mod ascensor;
pub mod control_de_trafico;
pub mod edificio;
pub mod errores;
pub mod identificadores;
pub mod marca_de_tiempo;
pub mod movimiento;
pub mod puertos;
pub mod servicio_del_ascensor;

pub use ascensor::{Ascensor, SentidoDeMovimiento};
pub use control_de_trafico::ControlDeTrafico;
pub use edificio::Edificio;
pub use errores::{
    ErrorDeMarcaDeTiempo, ErrorDelControlDeTrafico, ErrorDelEdificio, ErrorDelHistorico,
    MotivoDeConfiguracionInvalida,
};
pub use identificadores::{IdentificadorDeAscensor, IdentificadorDePlanta};
pub use marca_de_tiempo::{DiaDeLaSemana, FranjaHoraria, MarcaDeTiempoUtc};
pub use movimiento::{MotivoDeMovimiento, Movimiento};
pub use puertos::{HistoricoDeMovimientos, Reloj};
pub use servicio_del_ascensor::{PASOS_MAXIMOS_DE_ESPERA_DE_LA_BOTONERA, ServicioDelAscensor};
