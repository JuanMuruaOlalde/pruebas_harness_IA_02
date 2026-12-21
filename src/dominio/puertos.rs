//! Puertos del dominio: lo que el dominio necesita del exterior.

use super::errores::ErrorDelHistorico;
use super::marca_de_tiempo::MarcaDeTiempoUtc;
use super::movimiento::Movimiento;

/// Fuente de la marca de tiempo actual.
pub trait Reloj {
    fn ahora(&self) -> MarcaDeTiempoUtc;
}

/// Registro permanente de los movimientos de los ascensores.
pub trait HistoricoDeMovimientos {
    fn registrar(&mut self, movimiento: Movimiento) -> Result<(), ErrorDelHistorico>;

    /// Movimientos con marca de tiempo entre `desde` y `hasta`, ambas incluidas,
    /// ordenados cronológicamente.
    fn movimientos_entre(
        &self,
        desde: MarcaDeTiempoUtc,
        hasta: MarcaDeTiempoUtc,
    ) -> Result<Vec<Movimiento>, ErrorDelHistorico>;
}
