//! Adaptadores: implementaciones de los puertos del dominio.

pub mod historico_en_archivo;
pub mod historico_en_memoria;
pub mod interfaz_grafica;
pub mod reloj_del_sistema;
pub mod reloj_manual;

pub use historico_en_archivo::HistoricoEnArchivo;
pub use historico_en_memoria::HistoricoEnMemoria;
pub use reloj_del_sistema::RelojDelSistema;
pub use reloj_manual::RelojManual;
