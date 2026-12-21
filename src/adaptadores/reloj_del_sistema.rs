//! Reloj que da la hora actual del sistema, en UTC.

use chrono::Utc;

use crate::dominio::{MarcaDeTiempoUtc, Reloj};

#[derive(Debug, Clone, Copy, Default)]
pub struct RelojDelSistema;

impl Reloj for RelojDelSistema {
    fn ahora(&self) -> MarcaDeTiempoUtc {
        MarcaDeTiempoUtc::desde_fecha_y_hora_de_chrono(Utc::now())
    }
}
