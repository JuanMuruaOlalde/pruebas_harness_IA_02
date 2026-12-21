//! Reloj que solo cambia cuando se le indica. Para tests y simulación.
//! Sus clones comparten la misma hora.

use std::cell::Cell;
use std::rc::Rc;

use crate::dominio::{MarcaDeTiempoUtc, Reloj};

#[derive(Debug, Clone)]
pub struct RelojManual {
    marca_de_tiempo_actual: Rc<Cell<MarcaDeTiempoUtc>>,
}

impl RelojManual {
    pub fn nuevo(marca_de_tiempo_inicial: MarcaDeTiempoUtc) -> Self {
        RelojManual {
            marca_de_tiempo_actual: Rc::new(Cell::new(marca_de_tiempo_inicial)),
        }
    }

    pub fn fijar(&self, marca_de_tiempo: MarcaDeTiempoUtc) {
        self.marca_de_tiempo_actual.set(marca_de_tiempo);
    }

    pub fn avanzar_segundos(&self, numero_de_segundos: u32) {
        self.fijar(self.ahora().sumar_segundos(numero_de_segundos));
    }
}

impl Reloj for RelojManual {
    fn ahora(&self) -> MarcaDeTiempoUtc {
        self.marca_de_tiempo_actual.get()
    }
}
