mod comun;

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use comun::*;
use pruebas_harness_ia_02::adaptadores::HistoricoEnArchivo;
use pruebas_harness_ia_02::dominio::{
    ErrorDelHistorico, HistoricoDeMovimientos, MarcaDeTiempoUtc, MotivoDeMovimiento, Movimiento,
};

/// Ruta única en el directorio temporal del sistema. Borra el archivo al salir de ámbito.
struct ArchivoTemporal {
    ruta: PathBuf,
}

impl ArchivoTemporal {
    fn nuevo(nombre_del_test: &str) -> Self {
        let nanosegundos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let ruta = std::env::temp_dir().join(format!(
            "historico_de_movimientos_{nombre_del_test}_{}_{nanosegundos}.txt",
            std::process::id()
        ));
        ArchivoTemporal { ruta }
    }
}

impl Drop for ArchivoTemporal {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.ruta);
    }
}

fn movimiento(
    marca_de_tiempo: MarcaDeTiempoUtc,
    numero_de_ascensor: u32,
    origen: i32,
    destino: i32,
    motivo: MotivoDeMovimiento,
) -> Movimiento {
    Movimiento {
        marca_de_tiempo,
        ascensor: ascensor(numero_de_ascensor),
        planta_de_origen: planta(origen),
        planta_de_destino: planta(destino),
        motivo,
    }
}

fn todos_los_movimientos(historico: &HistoricoEnArchivo) -> Vec<Movimiento> {
    historico
        .movimientos_entre(marca(2000, 1, 1, 0, 0, 0), marca(2100, 1, 1, 0, 0, 0))
        .unwrap()
}

#[test]
fn el_historico_en_archivo_crea_el_archivo_si_no_existe() {
    let archivo = ArchivoTemporal::nuevo("crea_el_archivo");
    assert!(!archivo.ruta.exists());

    let historico = HistoricoEnArchivo::abrir(&archivo.ruta).unwrap();

    assert!(archivo.ruta.exists());
    assert!(todos_los_movimientos(&historico).is_empty());
}

#[test]
fn el_historico_en_archivo_guarda_cada_movimiento_en_una_linea_legible() {
    let archivo = ArchivoTemporal::nuevo("linea_legible");
    let mut historico = HistoricoEnArchivo::abrir(&archivo.ruta).unwrap();

    historico
        .registrar(movimiento(
            marca(2026, 12, 21, 8, 15, 0),
            3,
            5,
            -2,
            MotivoDeMovimiento::AtenderLlamada,
        ))
        .unwrap();
    historico
        .registrar(movimiento(
            marca(2026, 12, 21, 8, 16, 30),
            1,
            0,
            4,
            MotivoDeMovimiento::Reposicionamiento,
        ))
        .unwrap();

    let contenido = std::fs::read_to_string(&archivo.ruta).unwrap();
    assert_eq!(
        contenido,
        "2026-12-21T08:15:00Z;3;5;-2;AtenderLlamada\n\
         2026-12-21T08:16:30Z;1;0;4;Reposicionamiento\n"
    );
}

#[test]
fn el_historico_en_archivo_conserva_los_movimientos_al_volver_a_abrirlo() {
    let archivo = ArchivoTemporal::nuevo("conserva_al_reabrir");
    let primer_movimiento = movimiento(
        marca(2026, 12, 21, 8, 15, 0),
        2,
        0,
        6,
        MotivoDeMovimiento::AtenderLlamada,
    );
    let segundo_movimiento = movimiento(
        marca(2026, 12, 21, 9, 0, 0),
        2,
        6,
        0,
        MotivoDeMovimiento::Reposicionamiento,
    );
    {
        let mut historico = HistoricoEnArchivo::abrir(&archivo.ruta).unwrap();
        historico.registrar(primer_movimiento).unwrap();
    }
    {
        let mut historico_reabierto = HistoricoEnArchivo::abrir(&archivo.ruta).unwrap();
        historico_reabierto.registrar(segundo_movimiento).unwrap();
    }

    let historico_reabierto_otra_vez = HistoricoEnArchivo::abrir(&archivo.ruta).unwrap();

    assert_eq!(
        todos_los_movimientos(&historico_reabierto_otra_vez),
        vec![primer_movimiento, segundo_movimiento]
    );
}

#[test]
fn el_historico_en_archivo_devuelve_los_movimientos_entre_dos_marcas_de_tiempo_incluidas() {
    let archivo = ArchivoTemporal::nuevo("entre_dos_marcas");
    let mut historico = HistoricoEnArchivo::abrir(&archivo.ruta).unwrap();
    let motivo = MotivoDeMovimiento::AtenderLlamada;
    let despues_del_rango = movimiento(marca(2026, 12, 21, 9, 0, 1), 1, 0, 5, motivo);
    let al_final_del_rango = movimiento(marca(2026, 12, 21, 9, 0, 0), 1, 0, 4, motivo);
    let al_inicio_del_rango = movimiento(marca(2026, 12, 21, 8, 0, 0), 1, 0, 2, motivo);
    let antes_del_rango = movimiento(marca(2026, 12, 21, 7, 59, 59), 1, 0, 1, motivo);
    for un_movimiento in [
        despues_del_rango,
        al_final_del_rango,
        al_inicio_del_rango,
        antes_del_rango,
    ] {
        historico.registrar(un_movimiento).unwrap();
    }

    let movimientos = historico
        .movimientos_entre(marca(2026, 12, 21, 8, 0, 0), marca(2026, 12, 21, 9, 0, 0))
        .unwrap();

    assert_eq!(movimientos, vec![al_inicio_del_rango, al_final_del_rango]);
}

#[test]
fn el_historico_en_archivo_con_una_linea_mal_formada_devuelve_error_al_leer() {
    let archivo = ArchivoTemporal::nuevo("linea_mal_formada");
    std::fs::write(
        &archivo.ruta,
        "2026-12-21T08:15:00Z;3;5;-2;AtenderLlamada\n\
         2026-12-21T08:16:00Z;3;5;Teletransporte\n",
    )
    .unwrap();
    let historico = HistoricoEnArchivo::abrir(&archivo.ruta).unwrap();

    let resultado =
        historico.movimientos_entre(marca(2000, 1, 1, 0, 0, 0), marca(2100, 1, 1, 0, 0, 0));

    assert_eq!(
        resultado,
        Err(ErrorDelHistorico::LineaMalFormada {
            numero_de_linea: 2,
            contenido: "2026-12-21T08:16:00Z;3;5;Teletransporte".to_string(),
        })
    );
}

#[test]
fn el_historico_en_archivo_guarda_y_lee_el_motivo_llevar_persona() {
    let archivo = ArchivoTemporal::nuevo("motivo_llevar_persona");
    let viaje_de_una_persona = movimiento(
        marca(2026, 12, 21, 8, 15, 5),
        1,
        0,
        6,
        MotivoDeMovimiento::LlevarPersona,
    );
    {
        let mut historico = HistoricoEnArchivo::abrir(&archivo.ruta).unwrap();
        historico.registrar(viaje_de_una_persona).unwrap();
    }

    let contenido = std::fs::read_to_string(&archivo.ruta).unwrap();
    let historico_reabierto = HistoricoEnArchivo::abrir(&archivo.ruta).unwrap();

    assert_eq!(contenido, "2026-12-21T08:15:05Z;1;0;6;LlevarPersona\n");
    assert_eq!(
        todos_los_movimientos(&historico_reabierto),
        vec![viaje_de_una_persona]
    );
}
