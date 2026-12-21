//! El reloj marca el lunes 21-12-2026 a las 08:15 UTC: la franja es «lunes de 08:00 a 08:59»
//! y el último mes empieza el 21-11-2026 a las 08:15.

mod comun;

use comun::*;
use pruebas_harness_ia_02::adaptadores::RelojManual;
use pruebas_harness_ia_02::dominio::{
    MarcaDeTiempoUtc, MotivoDeMovimiento, Movimiento, ServicioDelAscensor,
};

fn reloj() -> RelojManual {
    RelojManual::nuevo(lunes_a_las_ocho_y_cuarto())
}

/// Un lunes anterior (dentro del último mes), dado por su mes y día, a la hora y minuto indicados.
fn lunes_anterior(mes_y_dia_del_lunes: (u32, u32), hora: u32, minuto: u32) -> MarcaDeTiempoUtc {
    let (mes, dia) = mes_y_dia_del_lunes;
    marca(2026, mes, dia, hora, minuto, 0)
}

const LUNES_14_DE_DICIEMBRE: (u32, u32) = (12, 14);
const LUNES_7_DE_DICIEMBRE: (u32, u32) = (12, 7);
const LUNES_30_DE_NOVIEMBRE: (u32, u32) = (11, 30);
const LUNES_23_DE_NOVIEMBRE: (u32, u32) = (11, 23);

fn llamadas_el_lunes_a_las_ocho(
    planta_de_la_llamada: i32,
    numero_de_llamadas: usize,
) -> Vec<Movimiento> {
    [
        LUNES_14_DE_DICIEMBRE,
        LUNES_7_DE_DICIEMBRE,
        LUNES_30_DE_NOVIEMBRE,
        LUNES_23_DE_NOVIEMBRE,
    ]
    .into_iter()
    .cycle()
    .take(numero_de_llamadas)
    .enumerate()
    .map(|(indice, lunes)| {
        let minuto = u32::try_from(indice * 7 % 60).expect("menos de 60");
        llamada_atendida(lunes_anterior(lunes, 8, minuto), planta_de_la_llamada)
    })
    .collect()
}

fn movimientos_de_reposicionamiento(control: &ControlDePrueba) -> Vec<Movimiento> {
    todos_los_movimientos(control)
        .into_iter()
        .filter(|movimiento| movimiento.motivo == MotivoDeMovimiento::Reposicionamiento)
        .collect()
}

fn destinos_de_los_ascensores(control: &ControlDePrueba) -> [Option<i32>; 3] {
    [1, 2, 3].map(|numero_de_ascensor| {
        planta_de_destino(control, numero_de_ascensor).map(|planta| planta.numero())
    })
}

#[test]
fn sin_llamadas_en_el_historico_el_reposicionamiento_no_mueve_ningun_ascensor() {
    let mut control = control_con_historico([0, 3, -1], historico_con([]), reloj());

    control.reposicionar_ascensores_libres().unwrap();

    assert_eq!(destinos_de_los_ascensores(&control), [None, None, None]);
    assert!(todos_los_movimientos(&control).is_empty());
}

#[test]
fn el_reposicionamiento_envia_un_ascensor_libre_a_la_planta_con_mas_llamadas_en_la_franja() {
    let historico = historico_con(llamadas_el_lunes_a_las_ocho(5, 3));
    let mut control = control_con_historico([0, 0, 0], historico, reloj());

    control.reposicionar_ascensores_libres().unwrap();

    assert_eq!(destinos_de_los_ascensores(&control), [Some(5), None, None]);
}

#[test]
fn el_reposicionamiento_reparte_los_ascensores_libres_entre_las_plantas_con_mas_llamadas() {
    let historico = historico_con(
        [
            llamadas_el_lunes_a_las_ocho(5, 4),
            llamadas_el_lunes_a_las_ocho(-2, 3),
            llamadas_el_lunes_a_las_ocho(3, 2),
            llamadas_el_lunes_a_las_ocho(7, 1),
        ]
        .concat(),
    );
    let mut control = control_con_historico([6, 0, -1], historico, reloj());

    control.reposicionar_ascensores_libres().unwrap();

    assert_eq!(
        destinos_de_los_ascensores(&control),
        [Some(5), Some(3), Some(-2)]
    );
}

#[test]
fn con_empate_de_llamadas_se_prioriza_la_planta_mas_cercana_a_la_principal() {
    let historico = historico_con(
        [
            llamadas_el_lunes_a_las_ocho(4, 2),
            llamadas_el_lunes_a_las_ocho(2, 2),
            llamadas_el_lunes_a_las_ocho(-2, 2),
            llamadas_el_lunes_a_las_ocho(1, 2),
        ]
        .concat(),
    );
    let mut control = control_con_historico([0, 0, 0], historico, reloj());

    control.reposicionar_ascensores_libres().unwrap();

    assert_eq!(
        destinos_de_los_ascensores(&control),
        [Some(1), Some(-2), Some(2)]
    );
}

#[test]
fn el_reposicionamiento_solo_tiene_en_cuenta_el_ultimo_mes() {
    let lunes_16_de_noviembre_hace_35_dias = marca(2026, 11, 16, 8, 10, 0);
    let historico = historico_con(
        [
            vec![llamada_atendida(lunes_16_de_noviembre_hace_35_dias, 5); 5],
            llamadas_el_lunes_a_las_ocho(3, 1),
        ]
        .concat(),
    );
    let mut control = control_con_historico([0, 0, 0], historico, reloj());

    control.reposicionar_ascensores_libres().unwrap();

    assert_eq!(destinos_de_los_ascensores(&control), [Some(3), None, None]);
}

#[test]
fn el_reposicionamiento_solo_tiene_en_cuenta_el_mismo_dia_de_la_semana() {
    let martes_15_de_diciembre = marca(2026, 12, 15, 8, 10, 0);
    let domingo_20_de_diciembre = marca(2026, 12, 20, 8, 10, 0);
    let historico = historico_con(
        [
            vec![llamada_atendida(martes_15_de_diciembre, 5); 5],
            vec![llamada_atendida(domingo_20_de_diciembre, 6); 5],
            llamadas_el_lunes_a_las_ocho(3, 1),
        ]
        .concat(),
    );
    let mut control = control_con_historico([0, 0, 0], historico, reloj());

    control.reposicionar_ascensores_libres().unwrap();

    assert_eq!(destinos_de_los_ascensores(&control), [Some(3), None, None]);
}

#[test]
fn el_reposicionamiento_solo_tiene_en_cuenta_la_misma_hora_del_dia() {
    let lunes_14_a_las_siete_y_59 = marca(2026, 12, 14, 7, 59, 59);
    let lunes_14_a_las_nueve = marca(2026, 12, 14, 9, 0, 0);
    let lunes_14_a_las_ocho_y_59 = marca(2026, 12, 14, 8, 59, 59);
    let historico = historico_con(
        [
            vec![llamada_atendida(lunes_14_a_las_siete_y_59, 5); 3],
            vec![llamada_atendida(lunes_14_a_las_nueve, 6); 3],
            vec![llamada_atendida(lunes_14_a_las_ocho_y_59, 3)],
        ]
        .concat(),
    );
    let mut control = control_con_historico([0, 0, 0], historico, reloj());

    control.reposicionar_ascensores_libres().unwrap();

    assert_eq!(destinos_de_los_ascensores(&control), [Some(3), None, None]);
}

#[test]
fn el_reposicionamiento_no_cuenta_los_movimientos_de_reposicionamiento() {
    let reposicionamientos_anteriores: Vec<Movimiento> = llamadas_el_lunes_a_las_ocho(5, 5)
        .into_iter()
        .map(|movimiento| Movimiento {
            motivo: MotivoDeMovimiento::Reposicionamiento,
            ..movimiento
        })
        .collect();
    let historico = historico_con(
        [
            reposicionamientos_anteriores,
            llamadas_el_lunes_a_las_ocho(3, 1),
        ]
        .concat(),
    );
    let mut control = control_con_historico([0, 0, 0], historico, reloj());

    control.reposicionar_ascensores_libres().unwrap();

    assert_eq!(destinos_de_los_ascensores(&control), [Some(3), None, None]);
}

#[test]
fn el_reposicionamiento_no_mueve_los_ascensores_que_atienden_llamadas() {
    let historico = historico_con(
        [
            llamadas_el_lunes_a_las_ocho(5, 3),
            llamadas_el_lunes_a_las_ocho(-2, 2),
        ]
        .concat(),
    );
    let mut control = control_con_historico([0, 0, 0], historico, reloj());
    control.llamar_desde_la_planta(planta(7)).unwrap();
    assert!(!esta_libre(&control, 1));

    control.reposicionar_ascensores_libres().unwrap();

    assert_eq!(
        destinos_de_los_ascensores(&control),
        [Some(7), Some(5), Some(-2)]
    );
}

#[test]
fn un_ascensor_libre_que_ya_esta_en_una_planta_objetivo_no_se_mueve() {
    let historico = historico_con(llamadas_el_lunes_a_las_ocho(5, 3));
    let mut control = control_con_historico([5, 0, 0], historico, reloj());

    control.reposicionar_ascensores_libres().unwrap();

    assert_eq!(destinos_de_los_ascensores(&control), [None, None, None]);
    assert!(movimientos_de_reposicionamiento(&control).is_empty());
}

#[test]
fn el_reposicionamiento_registra_sus_movimientos_en_el_historico() {
    let historico = historico_con(
        [
            llamadas_el_lunes_a_las_ocho(5, 2),
            llamadas_el_lunes_a_las_ocho(-1, 1),
        ]
        .concat(),
    );
    let mut control = control_con_historico([0, 0, 0], historico, reloj());

    control.reposicionar_ascensores_libres().unwrap();

    assert_eq!(
        movimientos_de_reposicionamiento(&control),
        vec![
            Movimiento {
                marca_de_tiempo: lunes_a_las_ocho_y_cuarto(),
                ascensor: ascensor(1),
                planta_de_origen: planta(0),
                planta_de_destino: planta(5),
                motivo: MotivoDeMovimiento::Reposicionamiento,
            },
            Movimiento {
                marca_de_tiempo: lunes_a_las_ocho_y_cuarto(),
                ascensor: ascensor(2),
                planta_de_origen: planta(0),
                planta_de_destino: planta(-1),
                motivo: MotivoDeMovimiento::Reposicionamiento,
            },
        ]
    );
}

#[test]
fn un_ascensor_que_se_esta_reposicionando_esta_libre_y_atiende_llamadas() {
    let historico = historico_con(llamadas_el_lunes_a_las_ocho(5, 3));
    let mut control = control_con_historico([0, 0, 0], historico, reloj());
    control.reposicionar_ascensores_libres().unwrap();
    avanzar_pasos(&mut control, 1);
    assert_eq!(planta_actual(&control, 1), planta(1));
    assert!(esta_libre(&control, 1));

    control.llamar_desde_la_planta(planta(2)).unwrap();

    assert_eq!(planta_de_destino(&control, 1), Some(planta(2)));
    assert!(!esta_libre(&control, 1));
    assert_eq!(planta_de_destino(&control, 2), None);
}

#[test]
fn el_reposicionamiento_no_cuenta_los_movimientos_de_llevar_persona() {
    let viajes_anteriores_hacia_la_planta_5: Vec<Movimiento> = llamadas_el_lunes_a_las_ocho(5, 5)
        .into_iter()
        .map(|movimiento| Movimiento {
            motivo: MotivoDeMovimiento::LlevarPersona,
            ..movimiento
        })
        .collect();
    let historico = historico_con(
        [
            viajes_anteriores_hacia_la_planta_5,
            llamadas_el_lunes_a_las_ocho(3, 1),
        ]
        .concat(),
    );
    let mut control = control_con_historico([0, 0, 0], historico, reloj());

    control.reposicionar_ascensores_libres().unwrap();

    assert_eq!(destinos_de_los_ascensores(&control), [Some(3), None, None]);
}

#[test]
fn el_reposicionamiento_no_mueve_los_ascensores_que_esperan_destino_o_llevan_a_una_persona() {
    let historico = historico_con(
        [
            llamadas_el_lunes_a_las_ocho(5, 3),
            llamadas_el_lunes_a_las_ocho(-2, 2),
        ]
        .concat(),
    );
    let mut control = control_con_historico([0, 3, 0], historico, reloj());
    control.llamar_desde_la_planta(planta(0)).unwrap();
    pulsar_botonera(&mut control, 1, 7);
    control.llamar_desde_la_planta(planta(3)).unwrap();
    assert_eq!(
        servicio(&control, 2),
        ServicioDelAscensor::EsperandoDestino { pasos_esperando: 0 }
    );

    control.reposicionar_ascensores_libres().unwrap();

    assert_eq!(
        destinos_de_los_ascensores(&control),
        [Some(7), None, Some(5)]
    );
    assert_eq!(planta_actual(&control, 2), planta(3));
}
