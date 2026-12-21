//! Identificadores de planta y de ascensor.

/// Número que distingue a cada planta del edificio.
/// 0 es la planta principal; positivos por encima y negativos por debajo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct IdentificadorDePlanta(i32);

impl IdentificadorDePlanta {
    pub const PLANTA_PRINCIPAL: IdentificadorDePlanta = IdentificadorDePlanta(0);

    pub const fn nuevo(numero_de_planta: i32) -> Self {
        IdentificadorDePlanta(numero_de_planta)
    }

    pub const fn numero(self) -> i32 {
        self.0
    }

    pub const fn planta_de_encima(self) -> Self {
        IdentificadorDePlanta(self.0 + 1)
    }

    pub const fn planta_de_debajo(self) -> Self {
        IdentificadorDePlanta(self.0 - 1)
    }

    /// Número de plantas que separan esta planta de la otra.
    pub const fn distancia_a(self, otra_planta: IdentificadorDePlanta) -> u32 {
        self.0.abs_diff(otra_planta.0)
    }
}

/// Número que distingue a cada ascensor del edificio. Se numeran desde 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct IdentificadorDeAscensor(u32);

impl IdentificadorDeAscensor {
    pub const fn nuevo(numero_de_ascensor: u32) -> Self {
        IdentificadorDeAscensor(numero_de_ascensor)
    }

    pub const fn numero(self) -> u32 {
        self.0
    }
}
