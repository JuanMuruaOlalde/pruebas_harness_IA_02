//! Histórico de movimientos en memoria. No es permanente: para tests y simulaciones cortas.

use crate::dominio::{ErrorDelHistorico, HistoricoDeMovimientos, MarcaDeTiempoUtc, Movimiento};

#[derive(Debug, Clone, Default)]
pub struct HistoricoEnMemoria {
    movimientos: Vec<Movimiento>,
}

impl HistoricoEnMemoria {
    pub fn nuevo() -> Self {
        Self::default()
    }
}

impl HistoricoDeMovimientos for HistoricoEnMemoria {
    fn registrar(&mut self, movimiento: Movimiento) -> Result<(), ErrorDelHistorico> {
        self.movimientos.push(movimiento);
        Ok(())
    }

    fn movimientos_entre(
        &self,
        desde: MarcaDeTiempoUtc,
        hasta: MarcaDeTiempoUtc,
    ) -> Result<Vec<Movimiento>, ErrorDelHistorico> {
        let mut movimientos_en_el_rango: Vec<Movimiento> = self
            .movimientos
            .iter()
            .filter(|movimiento| (desde..=hasta).contains(&movimiento.marca_de_tiempo))
            .copied()
            .collect();
        movimientos_en_el_rango.sort_by_key(|movimiento| movimiento.marca_de_tiempo);
        Ok(movimientos_en_el_rango)
    }
}
