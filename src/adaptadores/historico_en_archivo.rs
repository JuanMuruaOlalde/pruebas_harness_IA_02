//! Histórico de movimientos permanente, en un archivo de texto.
//!
//! Una línea por movimiento: `AAAA-MM-DDTHH:MM:SSZ;ascensor;origen;destino;motivo`.
//! Cada movimiento nuevo se añade al final del archivo.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::dominio::{
    ErrorDelHistorico, HistoricoDeMovimientos, IdentificadorDeAscensor, IdentificadorDePlanta,
    MarcaDeTiempoUtc, MotivoDeMovimiento, Movimiento,
};

const SEPARADOR_DE_CAMPOS: char = ';';

#[derive(Debug, Clone)]
pub struct HistoricoEnArchivo {
    ruta_del_archivo: PathBuf,
}

impl HistoricoEnArchivo {
    /// Abre el histórico guardado en el archivo indicado. Si el archivo no existe, lo crea vacío.
    pub fn abrir(ruta_del_archivo: impl AsRef<Path>) -> Result<Self, ErrorDelHistorico> {
        let ruta_del_archivo = ruta_del_archivo.as_ref().to_path_buf();
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(&ruta_del_archivo)
            .map_err(|error| {
                ErrorDelHistorico::NoSePudoEscribir(describir_error(&ruta_del_archivo, &error))
            })?;
        Ok(HistoricoEnArchivo { ruta_del_archivo })
    }

    fn leer_todos_los_movimientos(&self) -> Result<Vec<Movimiento>, ErrorDelHistorico> {
        let contenido = fs::read_to_string(&self.ruta_del_archivo).map_err(|error| {
            ErrorDelHistorico::NoSePudoLeer(format!("{}: {error}", self.ruta_del_archivo.display()))
        })?;
        contenido
            .lines()
            .enumerate()
            .filter(|(_, linea)| !linea.trim().is_empty())
            .map(|(indice, linea)| {
                movimiento_desde_linea(linea).ok_or_else(|| ErrorDelHistorico::LineaMalFormada {
                    numero_de_linea: indice + 1,
                    contenido: linea.to_string(),
                })
            })
            .collect()
    }
}

impl HistoricoDeMovimientos for HistoricoEnArchivo {
    fn registrar(&mut self, movimiento: Movimiento) -> Result<(), ErrorDelHistorico> {
        let error_de_escritura = |error: io::Error| {
            ErrorDelHistorico::NoSePudoEscribir(describir_error(&self.ruta_del_archivo, &error))
        };
        let mut archivo = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.ruta_del_archivo)
            .map_err(error_de_escritura)?;
        writeln!(archivo, "{}", movimiento_a_linea(&movimiento)).map_err(error_de_escritura)
    }

    fn movimientos_entre(
        &self,
        desde: MarcaDeTiempoUtc,
        hasta: MarcaDeTiempoUtc,
    ) -> Result<Vec<Movimiento>, ErrorDelHistorico> {
        let mut movimientos_en_el_rango: Vec<Movimiento> = self
            .leer_todos_los_movimientos()?
            .into_iter()
            .filter(|movimiento| (desde..=hasta).contains(&movimiento.marca_de_tiempo))
            .collect();
        movimientos_en_el_rango.sort_by_key(|movimiento| movimiento.marca_de_tiempo);
        Ok(movimientos_en_el_rango)
    }
}

fn describir_error(ruta_del_archivo: &Path, error: &io::Error) -> String {
    format!("{}: {error}", ruta_del_archivo.display())
}

fn movimiento_a_linea(movimiento: &Movimiento) -> String {
    [
        movimiento.marca_de_tiempo.a_texto_iso_8601(),
        movimiento.ascensor.numero().to_string(),
        movimiento.planta_de_origen.numero().to_string(),
        movimiento.planta_de_destino.numero().to_string(),
        motivo_a_texto(movimiento.motivo).to_string(),
    ]
    .join(&SEPARADOR_DE_CAMPOS.to_string())
}

fn movimiento_desde_linea(linea: &str) -> Option<Movimiento> {
    let campos: Vec<&str> = linea.split(SEPARADOR_DE_CAMPOS).collect();
    let [marca_de_tiempo, ascensor, origen, destino, motivo] = campos.as_slice() else {
        return None;
    };
    Some(Movimiento {
        marca_de_tiempo: MarcaDeTiempoUtc::desde_texto_iso_8601(marca_de_tiempo).ok()?,
        ascensor: IdentificadorDeAscensor::nuevo(ascensor.parse().ok()?),
        planta_de_origen: IdentificadorDePlanta::nuevo(origen.parse().ok()?),
        planta_de_destino: IdentificadorDePlanta::nuevo(destino.parse().ok()?),
        motivo: motivo_desde_texto(motivo)?,
    })
}

fn motivo_a_texto(motivo: MotivoDeMovimiento) -> &'static str {
    match motivo {
        MotivoDeMovimiento::AtenderLlamada => "AtenderLlamada",
        MotivoDeMovimiento::LlevarPersona => "LlevarPersona",
        MotivoDeMovimiento::Reposicionamiento => "Reposicionamiento",
    }
}

fn motivo_desde_texto(texto: &str) -> Option<MotivoDeMovimiento> {
    match texto {
        "AtenderLlamada" => Some(MotivoDeMovimiento::AtenderLlamada),
        "LlevarPersona" => Some(MotivoDeMovimiento::LlevarPersona),
        "Reposicionamiento" => Some(MotivoDeMovimiento::Reposicionamiento),
        _ => None,
    }
}
