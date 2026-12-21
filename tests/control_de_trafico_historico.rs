mod comun;

use comun::*;
use pruebas_harness_ia_02::adaptadores::RelojManual;
use pruebas_harness_ia_02::dominio::{MotivoDeMovimiento, Movimiento};

#[test]
fn enviar_un_ascensor_a_una_llamada_registra_un_movimiento_completo() {
    let reloj = RelojManual::nuevo(lunes_a_las_ocho_y_cuarto());
    let mut control = control_con_ascensores_en_las_plantas([0, -2, 5], reloj);

    control.llamar_desde_la_planta(planta(4)).unwrap();

    assert_eq!(
        todos_los_movimientos(&control),
        vec![Movimiento {
            marca_de_tiempo: lunes_a_las_ocho_y_cuarto(),
            ascensor: ascensor(3),
            planta_de_origen: planta(5),
            planta_de_destino: planta(4),
            motivo: MotivoDeMovimiento::AtenderLlamada,
        }]
    );
}

#[test]
fn atender_una_llamada_sin_moverse_registra_un_movimiento_con_origen_igual_al_destino() {
    let mut control = control_estandar();

    control.llamar_desde_la_planta(planta(0)).unwrap();

    assert_eq!(
        todos_los_movimientos(&control),
        vec![Movimiento {
            marca_de_tiempo: lunes_a_las_ocho_y_cuarto(),
            ascensor: ascensor(1),
            planta_de_origen: planta(0),
            planta_de_destino: planta(0),
            motivo: MotivoDeMovimiento::AtenderLlamada,
        }]
    );
}

#[test]
fn una_llamada_pendiente_registra_su_movimiento_con_la_marca_de_tiempo_de_su_asignacion() {
    let reloj = RelojManual::nuevo(lunes_a_las_ocho_y_cuarto());
    let mut control = control_con_ascensores_en_las_plantas([0, 0, 0], reloj.clone());
    control.llamar_desde_la_planta(planta(1)).unwrap();
    control.llamar_desde_la_planta(planta(6)).unwrap();
    control.llamar_desde_la_planta(planta(7)).unwrap();
    control.llamar_desde_la_planta(planta(-2)).unwrap();
    assert_eq!(todos_los_movimientos(&control).len(), 3);
    avanzar_pasos(&mut control, 1);
    pulsar_botonera(&mut control, 1, 2);

    reloj.avanzar_segundos(10);
    avanzar_pasos(&mut control, 1);

    let movimientos = todos_los_movimientos(&control);
    assert_eq!(movimientos.len(), 5);
    assert_eq!(
        movimientos[4],
        Movimiento {
            marca_de_tiempo: marca(2026, 12, 21, 8, 15, 10),
            ascensor: ascensor(1),
            planta_de_origen: planta(2),
            planta_de_destino: planta(-2),
            motivo: MotivoDeMovimiento::AtenderLlamada,
        }
    );
}

#[test]
fn una_llamada_ignorada_no_registra_ningun_movimiento() {
    let mut control = control_estandar();
    control.llamar_desde_la_planta(planta(5)).unwrap();

    control.llamar_desde_la_planta(planta(5)).unwrap();
    let _ = control.llamar_desde_la_planta(planta(8));

    assert_eq!(todos_los_movimientos(&control).len(), 1);
}

#[test]
fn pulsar_la_botonera_registra_un_movimiento_con_motivo_llevar_persona() {
    let reloj = RelojManual::nuevo(lunes_a_las_ocho_y_cuarto());
    let mut control = control_con_ascensores_en_las_plantas([0, 0, 0], reloj.clone());
    control.llamar_desde_la_planta(planta(0)).unwrap();
    reloj.avanzar_segundos(5);

    pulsar_botonera(&mut control, 1, 6);

    assert_eq!(
        todos_los_movimientos(&control),
        vec![
            Movimiento {
                marca_de_tiempo: lunes_a_las_ocho_y_cuarto(),
                ascensor: ascensor(1),
                planta_de_origen: planta(0),
                planta_de_destino: planta(0),
                motivo: MotivoDeMovimiento::AtenderLlamada,
            },
            Movimiento {
                marca_de_tiempo: marca(2026, 12, 21, 8, 15, 5),
                ascensor: ascensor(1),
                planta_de_origen: planta(0),
                planta_de_destino: planta(6),
                motivo: MotivoDeMovimiento::LlevarPersona,
            },
        ]
    );
}

#[test]
fn pulsar_en_la_botonera_la_planta_actual_no_registra_ningun_movimiento() {
    let mut control = control_estandar();
    control.llamar_desde_la_planta(planta(0)).unwrap();

    pulsar_botonera(&mut control, 1, 0);

    assert_eq!(todos_los_movimientos(&control).len(), 1);
}
