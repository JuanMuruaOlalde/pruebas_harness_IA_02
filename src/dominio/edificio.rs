//! Edificio: rango de plantas y conjunto de ascensores.

use super::ascensor::{Ascensor, SentidoDeMovimiento};
use super::errores::{ErrorDelEdificio, MotivoDeConfiguracionInvalida};
use super::identificadores::{IdentificadorDeAscensor, IdentificadorDePlanta};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edificio {
    planta_mas_baja: IdentificadorDePlanta,
    planta_mas_alta: IdentificadorDePlanta,
    ascensores: Vec<Ascensor>,
}

impl Edificio {
    pub const PLANTA_MAS_BAJA_DEL_EDIFICIO_ESTANDAR: IdentificadorDePlanta =
        IdentificadorDePlanta::nuevo(-2);
    pub const PLANTA_MAS_ALTA_DEL_EDIFICIO_ESTANDAR: IdentificadorDePlanta =
        IdentificadorDePlanta::nuevo(7);
    pub const NUMERO_DE_ASCENSORES_DEL_EDIFICIO_ESTANDAR: u32 = 3;

    /// El edificio de la simulación: plantas de la -2 a la 7 y 3 ascensores.
    pub fn estandar() -> Self {
        Self::construir_sin_validar(
            Self::PLANTA_MAS_BAJA_DEL_EDIFICIO_ESTANDAR,
            Self::PLANTA_MAS_ALTA_DEL_EDIFICIO_ESTANDAR,
            Self::NUMERO_DE_ASCENSORES_DEL_EDIFICIO_ESTANDAR,
        )
    }

    /// Crea un edificio con el rango de plantas y el número de ascensores indicados.
    /// Todos los ascensores empiezan parados en la planta principal.
    pub fn nuevo(
        planta_mas_baja: IdentificadorDePlanta,
        planta_mas_alta: IdentificadorDePlanta,
        numero_de_ascensores: u32,
    ) -> Result<Self, ErrorDelEdificio> {
        Self::validar_configuracion(planta_mas_baja, planta_mas_alta, numero_de_ascensores)
            .map_err(ErrorDelEdificio::ConfiguracionInvalida)?;
        Ok(Self::construir_sin_validar(
            planta_mas_baja,
            planta_mas_alta,
            numero_de_ascensores,
        ))
    }

    fn validar_configuracion(
        planta_mas_baja: IdentificadorDePlanta,
        planta_mas_alta: IdentificadorDePlanta,
        numero_de_ascensores: u32,
    ) -> Result<(), MotivoDeConfiguracionInvalida> {
        if planta_mas_baja > planta_mas_alta {
            return Err(MotivoDeConfiguracionInvalida::PlantaMasBajaPorEncimaDeLaMasAlta);
        }
        if !(planta_mas_baja..=planta_mas_alta).contains(&IdentificadorDePlanta::PLANTA_PRINCIPAL) {
            return Err(MotivoDeConfiguracionInvalida::PlantaPrincipalFueraDelRango);
        }
        if numero_de_ascensores == 0 {
            return Err(MotivoDeConfiguracionInvalida::SinAscensores);
        }
        Ok(())
    }

    fn construir_sin_validar(
        planta_mas_baja: IdentificadorDePlanta,
        planta_mas_alta: IdentificadorDePlanta,
        numero_de_ascensores: u32,
    ) -> Self {
        let ascensores = (1..=numero_de_ascensores)
            .map(IdentificadorDeAscensor::nuevo)
            .map(Ascensor::nuevo_en_la_planta_principal)
            .collect();
        Edificio {
            planta_mas_baja,
            planta_mas_alta,
            ascensores,
        }
    }

    pub fn planta_mas_baja(&self) -> IdentificadorDePlanta {
        self.planta_mas_baja
    }

    pub fn planta_mas_alta(&self) -> IdentificadorDePlanta {
        self.planta_mas_alta
    }

    pub fn contiene_la_planta(&self, planta: IdentificadorDePlanta) -> bool {
        (self.planta_mas_baja..=self.planta_mas_alta).contains(&planta)
    }

    pub fn identificadores_de_ascensores(&self) -> Vec<IdentificadorDeAscensor> {
        self.ascensores
            .iter()
            .map(Ascensor::identificador)
            .collect()
    }

    pub fn planta_actual_del_ascensor(
        &self,
        identificador_de_ascensor: IdentificadorDeAscensor,
    ) -> Result<IdentificadorDePlanta, ErrorDelEdificio> {
        self.buscar_ascensor(identificador_de_ascensor)
            .map(Ascensor::planta_actual)
    }

    pub fn planta_de_destino_del_ascensor(
        &self,
        identificador_de_ascensor: IdentificadorDeAscensor,
    ) -> Result<Option<IdentificadorDePlanta>, ErrorDelEdificio> {
        self.buscar_ascensor(identificador_de_ascensor)
            .map(Ascensor::planta_de_destino)
    }

    pub fn sentido_de_movimiento_del_ascensor(
        &self,
        identificador_de_ascensor: IdentificadorDeAscensor,
    ) -> Result<SentidoDeMovimiento, ErrorDelEdificio> {
        self.buscar_ascensor(identificador_de_ascensor)
            .map(Ascensor::sentido_de_movimiento)
    }

    /// Indica al ascensor la planta a la que ha de ir. No lo mueve: el movimiento
    /// ocurre al avanzar la simulación.
    pub fn indicar_destino_al_ascensor(
        &mut self,
        identificador_de_ascensor: IdentificadorDeAscensor,
        planta_de_destino: IdentificadorDePlanta,
    ) -> Result<(), ErrorDelEdificio> {
        if !self.contiene_la_planta(planta_de_destino) {
            return Err(ErrorDelEdificio::PlantaFueraDelEdificio(planta_de_destino));
        }
        self.buscar_ascensor_para_modificarlo(identificador_de_ascensor)?
            .indicar_destino(planta_de_destino);
        Ok(())
    }

    /// Avanza un paso de simulación: cada ascensor con destino se mueve una planta hacia él.
    pub fn avanzar_un_paso(&mut self) {
        self.ascensores
            .iter_mut()
            .for_each(Ascensor::avanzar_un_paso);
    }

    fn buscar_ascensor(
        &self,
        identificador_de_ascensor: IdentificadorDeAscensor,
    ) -> Result<&Ascensor, ErrorDelEdificio> {
        self.ascensores
            .iter()
            .find(|ascensor| ascensor.identificador() == identificador_de_ascensor)
            .ok_or(ErrorDelEdificio::AscensorInexistente(
                identificador_de_ascensor,
            ))
    }

    fn buscar_ascensor_para_modificarlo(
        &mut self,
        identificador_de_ascensor: IdentificadorDeAscensor,
    ) -> Result<&mut Ascensor, ErrorDelEdificio> {
        self.ascensores
            .iter_mut()
            .find(|ascensor| ascensor.identificador() == identificador_de_ascensor)
            .ok_or(ErrorDelEdificio::AscensorInexistente(
                identificador_de_ascensor,
            ))
    }
}
