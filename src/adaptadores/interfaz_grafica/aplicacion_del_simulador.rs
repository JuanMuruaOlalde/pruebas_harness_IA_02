//! Dibujo de la interfaz con egui. No tiene lógica propia: pinta la `VistaDelSimulador`
//! y convierte los clics del usuario en `AccionDelUsuario`.

use std::time::{Duration, Instant};

use eframe::egui;

use super::simulador_de_la_interfaz::{
    AccionDelUsuario, SimuladorDeLaInterfaz, VistaDeUnAscensor, VistaDelSimulador,
};
use crate::dominio::{HistoricoDeMovimientos, IdentificadorDePlanta, Reloj, SentidoDeMovimiento};

pub const TITULO_DE_LA_VENTANA: &str = "Simulador de ascensores";

/// Con el avance automático activo, se ejecuta un paso de simulación cada este tiempo.
pub const INTERVALO_DEL_AVANCE_AUTOMATICO: Duration = Duration::from_secs(1);

pub struct AplicacionDelSimulador<H: HistoricoDeMovimientos, R: Reloj> {
    simulador: SimuladorDeLaInterfaz<H, R>,
    instante_del_ultimo_paso_automatico: Instant,
}

impl<H: HistoricoDeMovimientos, R: Reloj> AplicacionDelSimulador<H, R> {
    pub fn nueva(simulador: SimuladorDeLaInterfaz<H, R>) -> Self {
        AplicacionDelSimulador {
            simulador,
            instante_del_ultimo_paso_automatico: Instant::now(),
        }
    }

    /// Ejecuta un paso si el avance automático está activo y ya ha pasado el intervalo,
    /// y pide a egui que vuelva a pintar a tiempo para el siguiente paso.
    fn avanzar_automaticamente_si_toca(&mut self, contexto: &egui::Context) {
        if !self.simulador.avance_automatico_activo() {
            self.instante_del_ultimo_paso_automatico = Instant::now();
            return;
        }
        let tiempo_desde_el_ultimo_paso = self.instante_del_ultimo_paso_automatico.elapsed();
        if tiempo_desde_el_ultimo_paso >= INTERVALO_DEL_AVANCE_AUTOMATICO {
            self.simulador.ejecutar(AccionDelUsuario::AvanzarUnPaso);
            self.instante_del_ultimo_paso_automatico = Instant::now();
        }
        let tiempo_hasta_el_siguiente_paso = INTERVALO_DEL_AVANCE_AUTOMATICO
            .saturating_sub(self.instante_del_ultimo_paso_automatico.elapsed());
        contexto.request_repaint_after(tiempo_hasta_el_siguiente_paso);
    }
}

impl<H: HistoricoDeMovimientos, R: Reloj> eframe::App for AplicacionDelSimulador<H, R> {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.avanzar_automaticamente_si_toca(ui.ctx());
        let vista = self.simulador.vista();
        let mut acciones_del_usuario = Vec::new();

        egui::Panel::top("barra_de_control").show(ui, |ui| {
            dibujar_la_barra_de_control(ui, &vista, &mut acciones_del_usuario);
        });
        egui::CentralPanel::default().show(ui, |ui| {
            dibujar_el_edificio(ui, &vista, &mut acciones_del_usuario);
            ui.separator();
            dibujar_las_botoneras(ui, &vista, &mut acciones_del_usuario);
        });

        for accion in acciones_del_usuario {
            self.simulador.ejecutar(accion);
        }
    }
}

fn dibujar_la_barra_de_control(
    ui: &mut egui::Ui,
    vista: &VistaDelSimulador,
    acciones_del_usuario: &mut Vec<AccionDelUsuario>,
) {
    ui.horizontal(|ui| {
        let texto_de_pausa = if vista.avance_automatico_activo {
            "Pausar"
        } else {
            "Reanudar"
        };
        if ui.button(texto_de_pausa).clicked() {
            acciones_del_usuario.push(AccionDelUsuario::PausarOReanudarElAvanceAutomatico);
        }
        if ui.button("Avanzar un paso").clicked() {
            acciones_del_usuario.push(AccionDelUsuario::AvanzarUnPaso);
        }
        ui.label(format!("Pasos simulados: {}", vista.pasos_simulados));
        if let Some(mensaje_de_error) = &vista.ultimo_mensaje_de_error {
            ui.colored_label(egui::Color32::RED, mensaje_de_error);
        }
    });
}

/// Rejilla con una fila por planta (de la más alta a la más baja) y una columna por ascensor.
fn dibujar_el_edificio(
    ui: &mut egui::Ui,
    vista: &VistaDelSimulador,
    acciones_del_usuario: &mut Vec<AccionDelUsuario>,
) {
    egui::Grid::new("edificio").striped(true).show(ui, |ui| {
        // Cabecera: número de planta, botón de llamada, marca de llamada pendiente y un ascensor por columna.
        ui.strong("Planta");
        ui.label("");
        ui.label("");
        for ascensor in &vista.ascensores {
            ui.strong(format!("Ascensor {}", ascensor.identificador.numero()));
        }
        ui.end_row();

        for &planta in &vista.plantas_de_la_mas_alta_a_la_mas_baja {
            ui.monospace(format!("{:>3}", planta.numero()));
            if ui.button("Llamar").clicked() {
                acciones_del_usuario.push(AccionDelUsuario::PulsarBotonDeLlamada(planta));
            }
            if vista.plantas_con_llamada_pendiente.contains(&planta) {
                ui.colored_label(egui::Color32::ORANGE, "pendiente");
            } else {
                ui.label("");
            }
            for ascensor in &vista.ascensores {
                if ascensor.planta_actual == planta {
                    ui.strong(simbolo_del_ascensor(ascensor));
                } else {
                    ui.label("·");
                }
            }
            ui.end_row();
        }
    });
}

fn simbolo_del_ascensor(ascensor: &VistaDeUnAscensor) -> String {
    let simbolo_del_sentido = match ascensor.sentido_de_movimiento {
        SentidoDeMovimiento::Subiendo => "▲",
        SentidoDeMovimiento::Bajando => "▼",
        SentidoDeMovimiento::Parado => "■",
    };
    format!("{simbolo_del_sentido} {}", ascensor.identificador.numero())
}

/// Un panel por ascensor con su servicio y su botonera (habilitada solo cuando espera destino).
fn dibujar_las_botoneras(
    ui: &mut egui::Ui,
    vista: &VistaDelSimulador,
    acciones_del_usuario: &mut Vec<AccionDelUsuario>,
) {
    for ascensor in &vista.ascensores {
        ui.group(|ui| {
            ui.label(format!(
                "Ascensor {}: {}",
                ascensor.identificador.numero(),
                ascensor.descripcion_del_servicio
            ));
            ui.horizontal(|ui| {
                ui.label("Botonera:");
                for &planta in vista.plantas_de_la_mas_alta_a_la_mas_baja.iter().rev() {
                    if boton_de_la_botonera(ui, ascensor.botonera_habilitada, planta).clicked() {
                        acciones_del_usuario.push(AccionDelUsuario::PulsarBotonDeLaBotonera(
                            ascensor.identificador,
                            planta,
                        ));
                    }
                }
            });
        });
    }
}

fn boton_de_la_botonera(
    ui: &mut egui::Ui,
    botonera_habilitada: bool,
    planta: IdentificadorDePlanta,
) -> egui::Response {
    ui.add_enabled(
        botonera_habilitada,
        egui::Button::new(planta.numero().to_string()),
    )
}
