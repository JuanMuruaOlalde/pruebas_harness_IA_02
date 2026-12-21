//! Errores del dominio de la simulación.

use super::identificadores::{IdentificadorDeAscensor, IdentificadorDePlanta};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotivoDeConfiguracionInvalida {
    PlantaMasBajaPorEncimaDeLaMasAlta,
    PlantaPrincipalFueraDelRango,
    SinAscensores,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorDelEdificio {
    AscensorInexistente(IdentificadorDeAscensor),
    PlantaFueraDelEdificio(IdentificadorDePlanta),
    ConfiguracionInvalida(MotivoDeConfiguracionInvalida),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorDelHistorico {
    NoSePudoEscribir(String),
    NoSePudoLeer(String),
    LineaMalFormada {
        numero_de_linea: usize,
        contenido: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorDelControlDeTrafico {
    Edificio(ErrorDelEdificio),
    Historico(ErrorDelHistorico),
    AscensorNoEsperaDestino(IdentificadorDeAscensor),
}

impl From<ErrorDelEdificio> for ErrorDelControlDeTrafico {
    fn from(error: ErrorDelEdificio) -> Self {
        ErrorDelControlDeTrafico::Edificio(error)
    }
}

impl From<ErrorDelHistorico> for ErrorDelControlDeTrafico {
    fn from(error: ErrorDelHistorico) -> Self {
        ErrorDelControlDeTrafico::Historico(error)
    }
}
