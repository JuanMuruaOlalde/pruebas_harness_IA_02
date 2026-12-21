//! Servicio del ascensor: en qué fase de un viaje está y cómo pasa de una fase a otra.

use super::identificadores::IdentificadorDePlanta;

/// Pasos de simulación que un ascensor espera destino antes de volver a estar libre
/// si nadie pulsa la botonera.
pub const PASOS_MAXIMOS_DE_ESPERA_DE_LA_BOTONERA: u32 = 5;

/// En qué fase de un viaje está un ascensor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServicioDelAscensor {
    /// No atiende a nadie. Puede estar parado o reposicionándose.
    Libre,
    /// Va a recoger a la persona a la planta de la llamada.
    AcudiendoALaLlamada {
        planta_de_la_llamada: IdentificadorDePlanta,
    },
    /// Está en la planta de la llamada, con la persona dentro, esperando que pulse la botonera.
    EsperandoDestino { pasos_esperando: u32 },
    /// Lleva a la persona a la planta que eligió en la botonera.
    LlevandoALaPersona {
        planta_de_destino: IdentificadorDePlanta,
    },
}

impl ServicioDelAscensor {
    /// Servicio de un ascensor al que se acaba de asignar una llamada: acude a ella o,
    /// si ya está en esa planta, espera destino.
    pub(super) fn al_asignarle_una_llamada(
        planta_actual: IdentificadorDePlanta,
        planta_de_la_llamada: IdentificadorDePlanta,
    ) -> Self {
        if planta_actual == planta_de_la_llamada {
            ServicioDelAscensor::EsperandoDestino { pasos_esperando: 0 }
        } else {
            ServicioDelAscensor::AcudiendoALaLlamada {
                planta_de_la_llamada,
            }
        }
    }

    /// Servicio tras un paso de simulación, sabiendo la planta en la que ha quedado el ascensor.
    pub(super) fn tras_avanzar_un_paso(self, planta_actual: IdentificadorDePlanta) -> Self {
        match self {
            ServicioDelAscensor::AcudiendoALaLlamada {
                planta_de_la_llamada,
            } if planta_actual == planta_de_la_llamada => {
                ServicioDelAscensor::EsperandoDestino { pasos_esperando: 0 }
            }
            ServicioDelAscensor::LlevandoALaPersona { planta_de_destino }
                if planta_actual == planta_de_destino =>
            {
                ServicioDelAscensor::Libre
            }
            ServicioDelAscensor::EsperandoDestino { pasos_esperando } => {
                let pasos_esperando_tras_el_paso = pasos_esperando + 1;
                if pasos_esperando_tras_el_paso >= PASOS_MAXIMOS_DE_ESPERA_DE_LA_BOTONERA {
                    ServicioDelAscensor::Libre
                } else {
                    ServicioDelAscensor::EsperandoDestino {
                        pasos_esperando: pasos_esperando_tras_el_paso,
                    }
                }
            }
            servicio_sin_cambios => servicio_sin_cambios,
        }
    }

    /// Planta de la llamada que el ascensor tiene en curso: a la que acude o en la que espera destino.
    pub(super) fn planta_de_la_llamada_en_curso(
        self,
        planta_actual: IdentificadorDePlanta,
    ) -> Option<IdentificadorDePlanta> {
        match self {
            ServicioDelAscensor::AcudiendoALaLlamada {
                planta_de_la_llamada,
            } => Some(planta_de_la_llamada),
            ServicioDelAscensor::EsperandoDestino { .. } => Some(planta_actual),
            ServicioDelAscensor::Libre | ServicioDelAscensor::LlevandoALaPersona { .. } => None,
        }
    }
}
