//! Movimiento: entrada del histórico de movimientos.

use super::identificadores::{IdentificadorDeAscensor, IdentificadorDePlanta};
use super::marca_de_tiempo::MarcaDeTiempoUtc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MotivoDeMovimiento {
    AtenderLlamada,
    LlevarPersona,
    Reposicionamiento,
}

/// Envío de un ascensor desde una planta de origen a una planta de destino.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Movimiento {
    pub marca_de_tiempo: MarcaDeTiempoUtc,
    pub ascensor: IdentificadorDeAscensor,
    pub planta_de_origen: IdentificadorDePlanta,
    pub planta_de_destino: IdentificadorDePlanta,
    pub motivo: MotivoDeMovimiento,
}
