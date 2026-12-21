use pruebas_harness_ia_02::adaptadores::HistoricoEnMemoria;
use pruebas_harness_ia_02::dominio::{
    HistoricoDeMovimientos, IdentificadorDeAscensor, IdentificadorDePlanta, MarcaDeTiempoUtc,
    MotivoDeMovimiento, Movimiento,
};

fn marca(dia: u32, hora: u32, minuto: u32) -> MarcaDeTiempoUtc {
    MarcaDeTiempoUtc::desde_componentes(2026, 12, dia, hora, minuto, 0)
        .expect("los componentes son válidos")
}

fn movimiento_en(marca_de_tiempo: MarcaDeTiempoUtc, planta_de_destino: i32) -> Movimiento {
    Movimiento {
        marca_de_tiempo,
        ascensor: IdentificadorDeAscensor::nuevo(1),
        planta_de_origen: IdentificadorDePlanta::PLANTA_PRINCIPAL,
        planta_de_destino: IdentificadorDePlanta::nuevo(planta_de_destino),
        motivo: MotivoDeMovimiento::AtenderLlamada,
    }
}

#[test]
fn el_historico_en_memoria_devuelve_los_movimientos_entre_dos_marcas_de_tiempo_incluidas() {
    let mut historico = HistoricoEnMemoria::nuevo();
    let antes_del_rango = movimiento_en(marca(21, 7, 59), 1);
    let al_inicio_del_rango = movimiento_en(marca(21, 8, 0), 2);
    let dentro_del_rango = movimiento_en(marca(21, 8, 30), 3);
    let al_final_del_rango = movimiento_en(marca(21, 9, 0), 4);
    let despues_del_rango = movimiento_en(marca(21, 9, 1), 5);
    for movimiento in [
        antes_del_rango,
        al_inicio_del_rango,
        dentro_del_rango,
        al_final_del_rango,
        despues_del_rango,
    ] {
        historico.registrar(movimiento).unwrap();
    }

    let movimientos = historico
        .movimientos_entre(marca(21, 8, 0), marca(21, 9, 0))
        .unwrap();

    assert_eq!(
        movimientos,
        vec![al_inicio_del_rango, dentro_del_rango, al_final_del_rango]
    );
}

#[test]
fn el_historico_en_memoria_devuelve_los_movimientos_ordenados_cronologicamente() {
    let mut historico = HistoricoEnMemoria::nuevo();
    let el_tercero = movimiento_en(marca(22, 10, 0), 3);
    let el_primero = movimiento_en(marca(20, 10, 0), 1);
    let el_segundo = movimiento_en(marca(21, 10, 0), 2);
    for movimiento in [el_tercero, el_primero, el_segundo] {
        historico.registrar(movimiento).unwrap();
    }

    let movimientos = historico
        .movimientos_entre(marca(1, 0, 0), marca(31, 23, 59))
        .unwrap();

    assert_eq!(movimientos, vec![el_primero, el_segundo, el_tercero]);
}
