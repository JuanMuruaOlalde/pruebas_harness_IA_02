//! Lógica de la interfaz: ejecuta las acciones del usuario sobre el control de tráfico
//! y prepara la vista que se dibuja. No depende de egui.

use crate::dominio::{
    ControlDeTrafico, ErrorDelControlDeTrafico, HistoricoDeMovimientos, IdentificadorDeAscensor,
    IdentificadorDePlanta, Reloj, SentidoDeMovimiento, ServicioDelAscensor,
};

/// Lo que el usuario puede hacer desde la interfaz.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccionDelUsuario {
    PulsarBotonDeLlamada(IdentificadorDePlanta),
    PulsarBotonDeLaBotonera(IdentificadorDeAscensor, IdentificadorDePlanta),
    AvanzarUnPaso,
    PausarOReanudarElAvanceAutomatico,
}

/// Lo que se dibuja de un ascensor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VistaDeUnAscensor {
    pub identificador: IdentificadorDeAscensor,
    pub planta_actual: IdentificadorDePlanta,
    pub planta_de_destino: Option<IdentificadorDePlanta>,
    pub sentido_de_movimiento: SentidoDeMovimiento,
    pub servicio: ServicioDelAscensor,
    pub descripcion_del_servicio: String,
    pub botonera_habilitada: bool,
}

/// Foto, de solo lectura, de todo lo que la interfaz dibuja.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VistaDelSimulador {
    pub plantas_de_la_mas_alta_a_la_mas_baja: Vec<IdentificadorDePlanta>,
    pub ascensores: Vec<VistaDeUnAscensor>,
    pub plantas_con_llamada_pendiente: Vec<IdentificadorDePlanta>,
    pub pasos_simulados: u64,
    pub avance_automatico_activo: bool,
    pub ultimo_mensaje_de_error: Option<String>,
}

pub struct SimuladorDeLaInterfaz<H: HistoricoDeMovimientos, R: Reloj> {
    control: ControlDeTrafico<H, R>,
    pasos_simulados: u64,
    avance_automatico_activo: bool,
    ultimo_mensaje_de_error: Option<String>,
}

impl<H: HistoricoDeMovimientos, R: Reloj> SimuladorDeLaInterfaz<H, R> {
    pub fn nuevo(control: ControlDeTrafico<H, R>) -> Self {
        SimuladorDeLaInterfaz {
            control,
            pasos_simulados: 0,
            avance_automatico_activo: true,
            ultimo_mensaje_de_error: None,
        }
    }

    /// Ejecuta la acción. Si falla, guarda su mensaje legible para mostrarlo;
    /// si va bien, borra el mensaje anterior.
    pub fn ejecutar(&mut self, accion: AccionDelUsuario) {
        let resultado = match accion {
            AccionDelUsuario::PulsarBotonDeLlamada(planta_de_la_llamada) => {
                self.control.llamar_desde_la_planta(planta_de_la_llamada)
            }
            AccionDelUsuario::PulsarBotonDeLaBotonera(ascensor, planta_de_destino) => self
                .control
                .pulsar_boton_de_la_botonera(ascensor, planta_de_destino),
            AccionDelUsuario::AvanzarUnPaso => self.avanzar_un_paso(),
            AccionDelUsuario::PausarOReanudarElAvanceAutomatico => {
                self.avance_automatico_activo = !self.avance_automatico_activo;
                Ok(())
            }
        };
        self.ultimo_mensaje_de_error = resultado.err().map(|error| error.to_string());
    }

    /// Consulta directa para quien solo necesita saber si avanzar (sin construir toda la vista).
    pub fn avance_automatico_activo(&self) -> bool {
        self.avance_automatico_activo
    }

    pub fn vista(&self) -> VistaDelSimulador {
        let edificio = self.control.edificio();
        let plantas_de_la_mas_alta_a_la_mas_baja = (edificio.planta_mas_baja().numero()
            ..=edificio.planta_mas_alta().numero())
            .rev()
            .map(IdentificadorDePlanta::nuevo)
            .collect();
        let ascensores = edificio
            .identificadores_de_ascensores()
            .into_iter()
            // Los identificadores salen del propio edificio, así que la vista de cada uno no falla.
            .filter_map(|identificador| self.vista_de_un_ascensor(identificador).ok())
            .collect();
        VistaDelSimulador {
            plantas_de_la_mas_alta_a_la_mas_baja,
            ascensores,
            plantas_con_llamada_pendiente: self.control.llamadas_pendientes(),
            pasos_simulados: self.pasos_simulados,
            avance_automatico_activo: self.avance_automatico_activo(),
            ultimo_mensaje_de_error: self.ultimo_mensaje_de_error.clone(),
        }
    }

    fn avanzar_un_paso(&mut self) -> Result<(), ErrorDelControlDeTrafico> {
        self.control.avanzar_un_paso()?;
        self.pasos_simulados += 1;
        Ok(())
    }

    fn vista_de_un_ascensor(
        &self,
        identificador: IdentificadorDeAscensor,
    ) -> Result<VistaDeUnAscensor, ErrorDelControlDeTrafico> {
        let edificio = self.control.edificio();
        let servicio = self.control.servicio_del_ascensor(identificador)?;
        Ok(VistaDeUnAscensor {
            identificador,
            planta_actual: edificio.planta_actual_del_ascensor(identificador)?,
            planta_de_destino: edificio.planta_de_destino_del_ascensor(identificador)?,
            sentido_de_movimiento: edificio.sentido_de_movimiento_del_ascensor(identificador)?,
            servicio,
            descripcion_del_servicio: describir_el_servicio(servicio),
            botonera_habilitada: matches!(servicio, ServicioDelAscensor::EsperandoDestino { .. }),
        })
    }
}

fn describir_el_servicio(servicio: ServicioDelAscensor) -> String {
    match servicio {
        ServicioDelAscensor::Libre => "Libre".to_string(),
        ServicioDelAscensor::AcudiendoALaLlamada {
            planta_de_la_llamada,
        } => format!("Acudiendo a la planta {}", planta_de_la_llamada.numero()),
        ServicioDelAscensor::EsperandoDestino { .. } => {
            "Esperando que se pulse la botonera".to_string()
        }
        ServicioDelAscensor::LlevandoALaPersona { planta_de_destino } => format!(
            "Llevando a una persona a la planta {}",
            planta_de_destino.numero()
        ),
    }
}
