//! Control de tráfico: decide qué ascensor atiende cada llamada y dónde esperan los ascensores libres.

use std::cmp::Reverse;
use std::collections::{BTreeMap, VecDeque};

use super::edificio::Edificio;
use super::errores::{ErrorDelControlDeTrafico, ErrorDelEdificio};
use super::identificadores::{IdentificadorDeAscensor, IdentificadorDePlanta};
use super::movimiento::{MotivoDeMovimiento, Movimiento};
use super::puertos::{HistoricoDeMovimientos, Reloj};
use super::servicio_del_ascensor::ServicioDelAscensor;

/// El último mes son los últimos 30 días hasta el momento actual.
const DIAS_DEL_ULTIMO_MES: u16 = 30;

pub struct ControlDeTrafico<H: HistoricoDeMovimientos, R: Reloj> {
    edificio: Edificio,
    historico: H,
    reloj: R,
    servicio_por_ascensor: BTreeMap<IdentificadorDeAscensor, ServicioDelAscensor>,
    llamadas_pendientes: VecDeque<IdentificadorDePlanta>,
}

impl<H: HistoricoDeMovimientos, R: Reloj> ControlDeTrafico<H, R> {
    pub fn nuevo(edificio: Edificio, historico: H, reloj: R) -> Self {
        let servicio_por_ascensor = edificio
            .identificadores_de_ascensores()
            .into_iter()
            .map(|identificador| (identificador, ServicioDelAscensor::Libre))
            .collect();
        ControlDeTrafico {
            edificio,
            historico,
            reloj,
            servicio_por_ascensor,
            llamadas_pendientes: VecDeque::new(),
        }
    }

    pub fn edificio(&self) -> &Edificio {
        &self.edificio
    }

    pub fn historico(&self) -> &H {
        &self.historico
    }

    /// Plantas de las llamadas pendientes, por orden de llegada.
    pub fn llamadas_pendientes(&self) -> Vec<IdentificadorDePlanta> {
        self.llamadas_pendientes.iter().copied().collect()
    }

    pub fn ascensor_esta_libre(
        &self,
        identificador_de_ascensor: IdentificadorDeAscensor,
    ) -> Result<bool, ErrorDelControlDeTrafico> {
        Ok(self.servicio_del_ascensor(identificador_de_ascensor)? == ServicioDelAscensor::Libre)
    }

    pub fn servicio_del_ascensor(
        &self,
        identificador_de_ascensor: IdentificadorDeAscensor,
    ) -> Result<ServicioDelAscensor, ErrorDelControlDeTrafico> {
        self.servicio_por_ascensor
            .get(&identificador_de_ascensor)
            .copied()
            .ok_or(ErrorDelEdificio::AscensorInexistente(identificador_de_ascensor).into())
    }

    /// La persona que está dentro del ascensor pulsa en la botonera su planta de destino.
    pub fn pulsar_boton_de_la_botonera(
        &mut self,
        identificador_de_ascensor: IdentificadorDeAscensor,
        planta_de_destino: IdentificadorDePlanta,
    ) -> Result<(), ErrorDelControlDeTrafico> {
        let ServicioDelAscensor::EsperandoDestino { .. } =
            self.servicio_del_ascensor(identificador_de_ascensor)?
        else {
            return Err(ErrorDelControlDeTrafico::AscensorNoEsperaDestino(
                identificador_de_ascensor,
            ));
        };
        if !self.edificio.contiene_la_planta(planta_de_destino) {
            return Err(ErrorDelEdificio::PlantaFueraDelEdificio(planta_de_destino).into());
        }
        let planta_actual = self
            .edificio
            .planta_actual_del_ascensor(identificador_de_ascensor)?;
        if planta_de_destino == planta_actual {
            self.servicio_por_ascensor
                .insert(identificador_de_ascensor, ServicioDelAscensor::Libre);
            return Ok(());
        }
        self.enviar_ascensor(
            identificador_de_ascensor,
            planta_de_destino,
            MotivoDeMovimiento::LlevarPersona,
        )?;
        self.servicio_por_ascensor.insert(
            identificador_de_ascensor,
            ServicioDelAscensor::LlevandoALaPersona { planta_de_destino },
        );
        Ok(())
    }

    /// Una persona pulsa el botón de llamada de la planta indicada.
    pub fn llamar_desde_la_planta(
        &mut self,
        planta_de_la_llamada: IdentificadorDePlanta,
    ) -> Result<(), ErrorDelControlDeTrafico> {
        if !self.edificio.contiene_la_planta(planta_de_la_llamada) {
            return Err(ErrorDelEdificio::PlantaFueraDelEdificio(planta_de_la_llamada).into());
        }
        if self.la_planta_ya_tiene_una_llamada_pendiente_o_en_curso(planta_de_la_llamada)? {
            return Ok(());
        }
        match self.ascensor_libre_mas_cercano_a(planta_de_la_llamada)? {
            Some(ascensor_libre) => self.atender_llamada(ascensor_libre, planta_de_la_llamada),
            None => {
                self.llamadas_pendientes.push_back(planta_de_la_llamada);
                Ok(())
            }
        }
    }

    /// Avanza un paso de simulación: mueve los ascensores, actualiza su servicio según adónde
    /// han llegado y asigna las llamadas pendientes a los ascensores libres.
    pub fn avanzar_un_paso(&mut self) -> Result<(), ErrorDelControlDeTrafico> {
        self.edificio.avanzar_un_paso();
        self.actualizar_el_servicio_de_los_ascensores_tras_el_paso()?;
        self.asignar_las_llamadas_pendientes_a_los_ascensores_libres()
    }

    /// Mueve los ascensores libres a las plantas con más llamadas en el último mes,
    /// dentro de la misma franja horaria (día de la semana y hora del día) que el momento actual.
    pub fn reposicionar_ascensores_libres(&mut self) -> Result<(), ErrorDelControlDeTrafico> {
        let plantas_objetivo = self.plantas_con_mas_llamadas_en_la_franja_horaria_actual()?;
        let mut ascensores_libres_sin_planta_objetivo = self.identificadores_de_ascensores_libres();
        for planta_objetivo in plantas_objetivo {
            let Some(ascensor_elegido) = self.ascensor_mas_cercano_de_entre(
                &ascensores_libres_sin_planta_objetivo,
                planta_objetivo,
            )?
            else {
                break;
            };
            ascensores_libres_sin_planta_objetivo
                .retain(|identificador| *identificador != ascensor_elegido);
            if self.planta_a_la_que_se_dirige(ascensor_elegido)? != planta_objetivo {
                self.enviar_ascensor(
                    ascensor_elegido,
                    planta_objetivo,
                    MotivoDeMovimiento::Reposicionamiento,
                )?;
            }
        }
        Ok(())
    }

    /// Plantas de las llamadas atendidas en el último mes, en la misma franja horaria que ahora,
    /// ordenadas de más a menos llamadas. Con empate, primero la más cercana a la planta principal
    /// y, después, la más baja.
    fn plantas_con_mas_llamadas_en_la_franja_horaria_actual(
        &self,
    ) -> Result<Vec<IdentificadorDePlanta>, ErrorDelControlDeTrafico> {
        let ahora = self.reloj.ahora();
        let inicio_del_ultimo_mes = ahora.restar_dias(DIAS_DEL_ULTIMO_MES);
        let franja_horaria_actual = ahora.franja_horaria();
        let mut numero_de_llamadas_por_planta: BTreeMap<IdentificadorDePlanta, u32> =
            BTreeMap::new();
        for movimiento in self
            .historico
            .movimientos_entre(inicio_del_ultimo_mes, ahora)?
        {
            let es_una_llamada_de_la_misma_franja_horaria = movimiento.motivo
                == MotivoDeMovimiento::AtenderLlamada
                && movimiento.marca_de_tiempo.franja_horaria() == franja_horaria_actual;
            if es_una_llamada_de_la_misma_franja_horaria {
                *numero_de_llamadas_por_planta
                    .entry(movimiento.planta_de_destino)
                    .or_default() += 1;
            }
        }
        let mut plantas: Vec<(IdentificadorDePlanta, u32)> =
            numero_de_llamadas_por_planta.into_iter().collect();
        plantas.sort_by_key(|(planta, numero_de_llamadas)| {
            (
                Reverse(*numero_de_llamadas),
                planta.distancia_a(IdentificadorDePlanta::PLANTA_PRINCIPAL),
                *planta,
            )
        });
        Ok(plantas.into_iter().map(|(planta, _)| planta).collect())
    }

    /// Su planta de destino o, si está parado, su planta actual.
    fn planta_a_la_que_se_dirige(
        &self,
        identificador_de_ascensor: IdentificadorDeAscensor,
    ) -> Result<IdentificadorDePlanta, ErrorDelControlDeTrafico> {
        match self
            .edificio
            .planta_de_destino_del_ascensor(identificador_de_ascensor)?
        {
            Some(planta_de_destino) => Ok(planta_de_destino),
            None => Ok(self
                .edificio
                .planta_actual_del_ascensor(identificador_de_ascensor)?),
        }
    }

    /// Una llamada está en curso mientras un ascensor acude a su planta o espera allí destino.
    fn la_planta_ya_tiene_una_llamada_pendiente_o_en_curso(
        &self,
        planta: IdentificadorDePlanta,
    ) -> Result<bool, ErrorDelControlDeTrafico> {
        if self.llamadas_pendientes.contains(&planta) {
            return Ok(true);
        }
        for (identificador, servicio) in &self.servicio_por_ascensor {
            let planta_actual = self.edificio.planta_actual_del_ascensor(*identificador)?;
            if servicio.planta_de_la_llamada_en_curso(planta_actual) == Some(planta) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn identificadores_de_ascensores_libres(&self) -> Vec<IdentificadorDeAscensor> {
        self.servicio_por_ascensor
            .iter()
            .filter(|(_, servicio)| **servicio == ServicioDelAscensor::Libre)
            .map(|(identificador, _)| *identificador)
            .collect()
    }

    /// El ascensor libre de menor distancia a la planta; con empate, el de menor identificador.
    fn ascensor_libre_mas_cercano_a(
        &self,
        planta: IdentificadorDePlanta,
    ) -> Result<Option<IdentificadorDeAscensor>, ErrorDelControlDeTrafico> {
        self.ascensor_mas_cercano_de_entre(&self.identificadores_de_ascensores_libres(), planta)
    }

    /// De entre los ascensores indicados, el de menor distancia a la planta;
    /// con empate, el de menor identificador.
    fn ascensor_mas_cercano_de_entre(
        &self,
        candidatos: &[IdentificadorDeAscensor],
        planta: IdentificadorDePlanta,
    ) -> Result<Option<IdentificadorDeAscensor>, ErrorDelControlDeTrafico> {
        let mut ascensor_mas_cercano: Option<(u32, IdentificadorDeAscensor)> = None;
        for &identificador in candidatos {
            let distancia = self
                .edificio
                .planta_actual_del_ascensor(identificador)?
                .distancia_a(planta);
            let candidato = (distancia, identificador);
            if ascensor_mas_cercano.is_none_or(|mas_cercano| candidato < mas_cercano) {
                ascensor_mas_cercano = Some(candidato);
            }
        }
        Ok(ascensor_mas_cercano.map(|(_, identificador)| identificador))
    }

    fn atender_llamada(
        &mut self,
        identificador_de_ascensor: IdentificadorDeAscensor,
        planta_de_la_llamada: IdentificadorDePlanta,
    ) -> Result<(), ErrorDelControlDeTrafico> {
        let planta_de_origen = self.enviar_ascensor(
            identificador_de_ascensor,
            planta_de_la_llamada,
            MotivoDeMovimiento::AtenderLlamada,
        )?;
        self.servicio_por_ascensor.insert(
            identificador_de_ascensor,
            ServicioDelAscensor::al_asignarle_una_llamada(planta_de_origen, planta_de_la_llamada),
        );
        Ok(())
    }

    /// Registra el movimiento en el histórico y, después, da el destino al ascensor.
    /// Si el registro falla, el ascensor no se mueve. Devuelve la planta de origen.
    fn enviar_ascensor(
        &mut self,
        identificador_de_ascensor: IdentificadorDeAscensor,
        planta_de_destino: IdentificadorDePlanta,
        motivo: MotivoDeMovimiento,
    ) -> Result<IdentificadorDePlanta, ErrorDelControlDeTrafico> {
        let planta_de_origen = self
            .edificio
            .planta_actual_del_ascensor(identificador_de_ascensor)?;
        self.historico.registrar(Movimiento {
            marca_de_tiempo: self.reloj.ahora(),
            ascensor: identificador_de_ascensor,
            planta_de_origen,
            planta_de_destino,
            motivo,
        })?;
        self.edificio
            .indicar_destino_al_ascensor(identificador_de_ascensor, planta_de_destino)?;
        Ok(planta_de_origen)
    }

    fn actualizar_el_servicio_de_los_ascensores_tras_el_paso(
        &mut self,
    ) -> Result<(), ErrorDelControlDeTrafico> {
        for (identificador, servicio) in self.servicio_por_ascensor.iter_mut() {
            let planta_actual = self.edificio.planta_actual_del_ascensor(*identificador)?;
            *servicio = servicio.tras_avanzar_un_paso(planta_actual);
        }
        Ok(())
    }

    fn asignar_las_llamadas_pendientes_a_los_ascensores_libres(
        &mut self,
    ) -> Result<(), ErrorDelControlDeTrafico> {
        while let Some(&planta_de_la_llamada) = self.llamadas_pendientes.front() {
            let Some(ascensor_libre) = self.ascensor_libre_mas_cercano_a(planta_de_la_llamada)?
            else {
                break;
            };
            self.llamadas_pendientes.pop_front();
            self.atender_llamada(ascensor_libre, planta_de_la_llamada)?;
        }
        Ok(())
    }
}
