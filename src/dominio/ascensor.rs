//! Ascensor: su posición, su destino y su movimiento.

use super::identificadores::{IdentificadorDeAscensor, IdentificadorDePlanta};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SentidoDeMovimiento {
    Subiendo,
    Bajando,
    Parado,
}

/// Ascensor del edificio. Solo el `Edificio` (raíz del agregado) puede crearlo y moverlo,
/// para garantizar que nunca se le indica un destino fuera del edificio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ascensor {
    identificador: IdentificadorDeAscensor,
    planta_actual: IdentificadorDePlanta,
    planta_de_destino: Option<IdentificadorDePlanta>,
}

impl Ascensor {
    /// Crea un ascensor parado en la planta principal.
    pub(super) fn nuevo_en_la_planta_principal(identificador: IdentificadorDeAscensor) -> Self {
        Ascensor {
            identificador,
            planta_actual: IdentificadorDePlanta::PLANTA_PRINCIPAL,
            planta_de_destino: None,
        }
    }

    pub fn identificador(&self) -> IdentificadorDeAscensor {
        self.identificador
    }

    pub fn planta_actual(&self) -> IdentificadorDePlanta {
        self.planta_actual
    }

    pub fn planta_de_destino(&self) -> Option<IdentificadorDePlanta> {
        self.planta_de_destino
    }

    pub fn sentido_de_movimiento(&self) -> SentidoDeMovimiento {
        match self.planta_de_destino {
            None => SentidoDeMovimiento::Parado,
            Some(planta_de_destino) if planta_de_destino > self.planta_actual => {
                SentidoDeMovimiento::Subiendo
            }
            Some(planta_de_destino) if planta_de_destino < self.planta_actual => {
                SentidoDeMovimiento::Bajando
            }
            Some(_) => SentidoDeMovimiento::Parado,
        }
    }

    /// Fija la planta de destino. Si es la planta actual, el ascensor queda parado sin destino.
    /// Un destino nuevo sustituye al anterior.
    pub(super) fn indicar_destino(&mut self, planta_de_destino: IdentificadorDePlanta) {
        self.planta_de_destino = if planta_de_destino == self.planta_actual {
            None
        } else {
            Some(planta_de_destino)
        };
    }

    /// Avanza un paso de simulación: se mueve una planta hacia su destino, si lo tiene.
    /// Al llegar al destino queda parado sin destino.
    pub(super) fn avanzar_un_paso(&mut self) {
        self.planta_actual = match self.sentido_de_movimiento() {
            SentidoDeMovimiento::Subiendo => self.planta_actual.planta_de_encima(),
            SentidoDeMovimiento::Bajando => self.planta_actual.planta_de_debajo(),
            SentidoDeMovimiento::Parado => self.planta_actual,
        };
        if self.planta_de_destino == Some(self.planta_actual) {
            self.planta_de_destino = None;
        }
    }
}
