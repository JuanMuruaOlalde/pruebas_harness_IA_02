//! Interfaz gráfica de usuario (adaptador de entrada).
//!
//! - `simulador_de_la_interfaz`: lógica de la interfaz, sin egui y con tests.
//! - `aplicacion_del_simulador`: dibujo con egui; solo pinta la vista y traduce clics en acciones.

pub mod aplicacion_del_simulador;
pub mod simulador_de_la_interfaz;

pub use aplicacion_del_simulador::{
    AplicacionDelSimulador, INTERVALO_DEL_AVANCE_AUTOMATICO, TITULO_DE_LA_VENTANA,
};
pub use simulador_de_la_interfaz::{
    AccionDelUsuario, SimuladorDeLaInterfaz, VistaDeUnAscensor, VistaDelSimulador,
};
