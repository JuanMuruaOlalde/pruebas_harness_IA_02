//! Aplicación de escritorio del simulador de ascensores.

use std::error::Error;

use eframe::egui;
use pruebas_harness_ia_02::adaptadores::interfaz_grafica::{
    AplicacionDelSimulador, SimuladorDeLaInterfaz, TITULO_DE_LA_VENTANA,
};
use pruebas_harness_ia_02::adaptadores::{HistoricoEnArchivo, RelojDelSistema};
use pruebas_harness_ia_02::dominio::{ControlDeTrafico, Edificio};

/// El histórico permanente se guarda en el directorio desde el que se ejecuta la aplicación.
const RUTA_DEL_HISTORICO_DE_MOVIMIENTOS: &str = "historico_de_movimientos.txt";

fn main() -> Result<(), Box<dyn Error>> {
    let historico = HistoricoEnArchivo::abrir(RUTA_DEL_HISTORICO_DE_MOVIMIENTOS)?;
    let control = ControlDeTrafico::nuevo(Edificio::estandar(), historico, RelojDelSistema);
    let simulador = SimuladorDeLaInterfaz::nuevo(control);

    let opciones_de_la_ventana = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(TITULO_DE_LA_VENTANA)
            .with_inner_size([900.0, 650.0]),
        ..Default::default()
    };
    eframe::run_native(
        TITULO_DE_LA_VENTANA,
        opciones_de_la_ventana,
        Box::new(|_contexto_de_creacion| Ok(Box::new(AplicacionDelSimulador::nueva(simulador)))),
    )?;
    Ok(())
}
