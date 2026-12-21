//! Errores del dominio de la simulación.
//!
//! Todos implementan `Display`, con mensajes en español pensados para el usuario, y `std::error::Error`.
//! Convenciones de los mensajes:
//! - Empiezan en mayúscula y no llevan punto final, salvo `MotivoDeConfiguracionInvalida`, que va en
//!   minúscula porque se muestra detrás de los dos puntos del error que lo envuelve.
//! - Un error que envuelve a otro incluye en su mensaje el del error envuelto, y por eso
//!   `source()` devuelve `None`: así el mensaje no se repite al recorrer la cadena de errores.

use std::error::Error;
use std::fmt;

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

impl fmt::Display for MotivoDeConfiguracionInvalida {
    fn fmt(&self, formateador: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mensaje = match self {
            MotivoDeConfiguracionInvalida::PlantaMasBajaPorEncimaDeLaMasAlta => {
                "la planta más baja está por encima de la más alta"
            }
            MotivoDeConfiguracionInvalida::PlantaPrincipalFueraDelRango => {
                "la planta principal (0) queda fuera del rango de plantas"
            }
            MotivoDeConfiguracionInvalida::SinAscensores => {
                "el edificio ha de tener al menos un ascensor"
            }
        };
        formateador.write_str(mensaje)
    }
}

impl Error for MotivoDeConfiguracionInvalida {}

impl fmt::Display for ErrorDelEdificio {
    fn fmt(&self, formateador: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErrorDelEdificio::AscensorInexistente(ascensor) => write!(
                formateador,
                "El ascensor {} no existe en el edificio",
                ascensor.numero()
            ),
            ErrorDelEdificio::PlantaFueraDelEdificio(planta) => write!(
                formateador,
                "La planta {} está fuera del edificio",
                planta.numero()
            ),
            ErrorDelEdificio::ConfiguracionInvalida(motivo) => write!(
                formateador,
                "La configuración del edificio no es válida: {motivo}"
            ),
        }
    }
}

impl Error for ErrorDelEdificio {}

impl fmt::Display for ErrorDelHistorico {
    fn fmt(&self, formateador: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErrorDelHistorico::NoSePudoEscribir(detalle) => write!(
                formateador,
                "No se pudo escribir en el histórico de movimientos: {detalle}"
            ),
            ErrorDelHistorico::NoSePudoLeer(detalle) => write!(
                formateador,
                "No se pudo leer el histórico de movimientos: {detalle}"
            ),
            ErrorDelHistorico::LineaMalFormada {
                numero_de_linea,
                contenido,
            } => write!(
                formateador,
                "La línea {numero_de_linea} del histórico de movimientos está mal formada: «{contenido}»"
            ),
        }
    }
}

impl Error for ErrorDelHistorico {}

impl fmt::Display for ErrorDelControlDeTrafico {
    fn fmt(&self, formateador: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErrorDelControlDeTrafico::Edificio(error) => error.fmt(formateador),
            ErrorDelControlDeTrafico::Historico(error) => error.fmt(formateador),
            ErrorDelControlDeTrafico::AscensorNoEsperaDestino(ascensor) => write!(
                formateador,
                "El ascensor {} no está esperando a que se pulse su botonera",
                ascensor.numero()
            ),
        }
    }
}

impl Error for ErrorDelControlDeTrafico {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorDeMarcaDeTiempo {
    ComponentesInvalidos,
    TextoNoIso8601Utc(String),
}

impl fmt::Display for ErrorDeMarcaDeTiempo {
    fn fmt(&self, formateador: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErrorDeMarcaDeTiempo::ComponentesInvalidos => {
                formateador.write_str("La fecha y hora indicadas no son válidas")
            }
            ErrorDeMarcaDeTiempo::TextoNoIso8601Utc(texto) => write!(
                formateador,
                "«{texto}» no es una fecha y hora UTC en formato ISO 8601 (AAAA-MM-DDTHH:MM:SSZ)"
            ),
        }
    }
}

impl Error for ErrorDeMarcaDeTiempo {}
