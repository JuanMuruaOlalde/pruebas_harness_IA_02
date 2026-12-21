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
