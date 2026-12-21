mod comun;

use comun::*;
use pruebas_harness_ia_02::adaptadores::RelojManual;
use pruebas_harness_ia_02::dominio::{ErrorDelControlDeTrafico, ErrorDelEdificio};

fn reloj() -> RelojManual {
    RelojManual::nuevo(lunes_a_las_ocho_y_cuarto())
}

#[test]
fn al_crear_el_control_todos_los_ascensores_estan_libres_y_no_hay_llamadas_pendientes() {
    let control = control_estandar();

    for numero_de_ascensor in 1..=3 {
        assert!(esta_libre(&control, numero_de_ascensor));
    }
    assert!(control.llamadas_pendientes().is_empty());
}

#[test]
fn una_llamada_envia_el_ascensor_libre_mas_cercano() {
    let mut control = control_con_ascensores_en_las_plantas([0, -2, 5], reloj());

    control.llamar_desde_la_planta(planta(4)).unwrap();

    assert_eq!(planta_de_destino(&control, 3), Some(planta(4)));
    assert_eq!(planta_de_destino(&control, 1), None);
    assert_eq!(planta_de_destino(&control, 2), None);
}

#[test]
fn con_empate_de_distancia_se_envia_el_ascensor_de_menor_identificador() {
    let mut control = control_con_ascensores_en_las_plantas([7, 1, 5], reloj());

    control.llamar_desde_la_planta(planta(3)).unwrap();

    assert_eq!(planta_de_destino(&control, 2), Some(planta(3)));
    assert_eq!(planta_de_destino(&control, 3), None);
}

#[test]
fn un_ascensor_que_atiende_una_llamada_no_esta_libre() {
    let mut control = control_estandar();

    control.llamar_desde_la_planta(planta(5)).unwrap();

    assert!(!esta_libre(&control, 1));
    assert!(esta_libre(&control, 2));
    assert!(esta_libre(&control, 3));
}

#[test]
fn una_llamada_desde_la_planta_de_un_ascensor_libre_se_atiende_sin_moverlo() {
    let mut control = control_con_ascensores_en_las_plantas([0, 3, 6], reloj());

    control.llamar_desde_la_planta(planta(3)).unwrap();

    assert_eq!(planta_actual(&control, 2), planta(3));
    assert_eq!(planta_de_destino(&control, 2), None);
    assert!(esta_libre(&control, 2));
    assert!(control.llamadas_pendientes().is_empty());
}

#[test]
fn el_ascensor_vuelve_a_estar_libre_al_llegar_a_la_planta_de_la_llamada() {
    let mut control = control_estandar();
    control.llamar_desde_la_planta(planta(3)).unwrap();

    avanzar_pasos(&mut control, 2);
    assert!(!esta_libre(&control, 1));

    avanzar_pasos(&mut control, 1);
    assert_eq!(planta_actual(&control, 1), planta(3));
    assert!(esta_libre(&control, 1));
}

#[test]
fn una_llamada_sin_ascensores_libres_queda_pendiente() {
    let mut control = control_estandar();
    control.llamar_desde_la_planta(planta(5)).unwrap();
    control.llamar_desde_la_planta(planta(6)).unwrap();
    control.llamar_desde_la_planta(planta(7)).unwrap();

    control.llamar_desde_la_planta(planta(-2)).unwrap();

    assert_eq!(control.llamadas_pendientes(), vec![planta(-2)]);
    for numero_de_ascensor in 1..=3 {
        assert_ne!(
            planta_de_destino(&control, numero_de_ascensor),
            Some(planta(-2))
        );
    }
}

#[test]
fn las_llamadas_pendientes_se_atienden_por_orden_de_llegada_al_quedar_libres_ascensores() {
    let mut control = control_estandar();
    control.llamar_desde_la_planta(planta(2)).unwrap();
    control.llamar_desde_la_planta(planta(6)).unwrap();
    control.llamar_desde_la_planta(planta(7)).unwrap();
    control.llamar_desde_la_planta(planta(-2)).unwrap();
    control.llamar_desde_la_planta(planta(-1)).unwrap();
    assert_eq!(control.llamadas_pendientes(), vec![planta(-2), planta(-1)]);

    avanzar_pasos(&mut control, 2);

    assert_eq!(planta_actual(&control, 1), planta(2));
    assert_eq!(planta_de_destino(&control, 1), Some(planta(-2)));
    assert!(!esta_libre(&control, 1));
    assert_eq!(control.llamadas_pendientes(), vec![planta(-1)]);
}

#[test]
fn una_llamada_desde_una_planta_con_llamada_en_curso_se_ignora() {
    let mut control = control_estandar();
    control.llamar_desde_la_planta(planta(5)).unwrap();

    control.llamar_desde_la_planta(planta(5)).unwrap();

    assert!(!esta_libre(&control, 1));
    assert!(esta_libre(&control, 2));
    assert!(esta_libre(&control, 3));
    assert!(control.llamadas_pendientes().is_empty());
}

#[test]
fn una_llamada_desde_una_planta_con_llamada_pendiente_se_ignora() {
    let mut control = control_estandar();
    control.llamar_desde_la_planta(planta(5)).unwrap();
    control.llamar_desde_la_planta(planta(6)).unwrap();
    control.llamar_desde_la_planta(planta(7)).unwrap();
    control.llamar_desde_la_planta(planta(-2)).unwrap();

    control.llamar_desde_la_planta(planta(-2)).unwrap();

    assert_eq!(control.llamadas_pendientes(), vec![planta(-2)]);
}

#[test]
fn una_llamada_desde_una_planta_fuera_del_edificio_devuelve_error() {
    let mut control = control_estandar();

    for numero_de_planta in [8, -3] {
        assert_eq!(
            control.llamar_desde_la_planta(planta(numero_de_planta)),
            Err(ErrorDelControlDeTrafico::Edificio(
                ErrorDelEdificio::PlantaFueraDelEdificio(planta(numero_de_planta))
            ))
        );
    }
    assert!(control.llamadas_pendientes().is_empty());
    for numero_de_ascensor in 1..=3 {
        assert!(esta_libre(&control, numero_de_ascensor));
    }
}
