mod comun;

use comun::*;
use pruebas_harness_ia_02::adaptadores::RelojManual;
use pruebas_harness_ia_02::dominio::{
    ErrorDelControlDeTrafico, ErrorDelEdificio, PASOS_MAXIMOS_DE_ESPERA_DE_LA_BOTONERA,
    SentidoDeMovimiento, ServicioDelAscensor,
};

fn reloj() -> RelojManual {
    RelojManual::nuevo(lunes_a_las_ocho_y_cuarto())
}

#[test]
fn el_servicio_de_cada_ascensor_se_puede_consultar_a_lo_largo_de_un_viaje() {
    let mut control = control_estandar();
    assert_eq!(servicio(&control, 1), ServicioDelAscensor::Libre);

    control.llamar_desde_la_planta(planta(2)).unwrap();
    assert_eq!(
        servicio(&control, 1),
        ServicioDelAscensor::AcudiendoALaLlamada {
            planta_de_la_llamada: planta(2)
        }
    );

    avanzar_pasos(&mut control, 2);
    assert_eq!(
        servicio(&control, 1),
        ServicioDelAscensor::EsperandoDestino { pasos_esperando: 0 }
    );

    pulsar_botonera(&mut control, 1, 5);
    assert_eq!(
        servicio(&control, 1),
        ServicioDelAscensor::LlevandoALaPersona {
            planta_de_destino: planta(5)
        }
    );

    avanzar_pasos(&mut control, 3);
    assert_eq!(servicio(&control, 1), ServicioDelAscensor::Libre);
}

#[test]
fn al_llegar_a_la_planta_de_la_llamada_el_ascensor_espera_el_destino_y_no_esta_libre() {
    let mut control = control_estandar();
    control.llamar_desde_la_planta(planta(3)).unwrap();

    avanzar_pasos(&mut control, 3);

    assert_eq!(planta_actual(&control, 1), planta(3));
    assert_eq!(planta_de_destino(&control, 1), None);
    assert!(!esta_libre(&control, 1));
    assert_eq!(
        servicio(&control, 1),
        ServicioDelAscensor::EsperandoDestino { pasos_esperando: 0 }
    );
}

#[test]
fn pulsar_la_botonera_envia_el_ascensor_al_destino_de_la_persona() {
    let mut control = control_estandar();
    control.llamar_desde_la_planta(planta(0)).unwrap();

    pulsar_botonera(&mut control, 1, 5);

    assert_eq!(planta_de_destino(&control, 1), Some(planta(5)));
    assert_eq!(
        control
            .edificio()
            .sentido_de_movimiento_del_ascensor(ascensor(1)),
        Ok(SentidoDeMovimiento::Subiendo)
    );
    avanzar_pasos(&mut control, 4);
    assert_eq!(planta_actual(&control, 1), planta(4));
}

#[test]
fn el_ascensor_vuelve_a_estar_libre_al_llegar_al_destino_de_la_persona() {
    let mut control = control_estandar();
    control.llamar_desde_la_planta(planta(0)).unwrap();
    pulsar_botonera(&mut control, 1, 5);

    avanzar_pasos(&mut control, 4);
    assert!(!esta_libre(&control, 1));

    avanzar_pasos(&mut control, 1);
    assert_eq!(planta_actual(&control, 1), planta(5));
    assert!(esta_libre(&control, 1));
}

#[test]
fn un_ascensor_que_lleva_a_una_persona_no_atiende_otras_llamadas() {
    let mut control = control_con_ascensores_en_las_plantas([0, 7, -2], reloj());
    control.llamar_desde_la_planta(planta(0)).unwrap();
    pulsar_botonera(&mut control, 1, 5);
    avanzar_pasos(&mut control, 1);

    control.llamar_desde_la_planta(planta(2)).unwrap();

    assert_eq!(planta_de_destino(&control, 1), Some(planta(5)));
    assert_eq!(planta_de_destino(&control, 3), Some(planta(2)));
    assert_eq!(planta_de_destino(&control, 2), None);
}

#[test]
fn las_llamadas_pendientes_se_asignan_al_quedar_libre_un_ascensor_tras_un_viaje() {
    let mut control = control_estandar();
    control.llamar_desde_la_planta(planta(4)).unwrap();
    control.llamar_desde_la_planta(planta(6)).unwrap();
    control.llamar_desde_la_planta(planta(7)).unwrap();
    control.llamar_desde_la_planta(planta(-2)).unwrap();
    avanzar_pasos(&mut control, 4);
    pulsar_botonera(&mut control, 1, 6);
    assert_eq!(control.llamadas_pendientes(), vec![planta(-2)]);

    avanzar_pasos(&mut control, 2);

    assert_eq!(planta_actual(&control, 1), planta(6));
    assert_eq!(planta_de_destino(&control, 1), Some(planta(-2)));
    assert_eq!(
        servicio(&control, 1),
        ServicioDelAscensor::AcudiendoALaLlamada {
            planta_de_la_llamada: planta(-2)
        }
    );
    assert!(control.llamadas_pendientes().is_empty());
}

#[test]
fn consultar_el_servicio_de_un_ascensor_inexistente_devuelve_error() {
    let control = control_estandar();

    assert_eq!(
        control.servicio_del_ascensor(ascensor(4)),
        Err(ErrorDelControlDeTrafico::Edificio(
            ErrorDelEdificio::AscensorInexistente(ascensor(4))
        ))
    );
}

#[test]
fn pulsar_en_la_botonera_la_planta_actual_deja_el_ascensor_libre() {
    let mut control = control_estandar();
    control.llamar_desde_la_planta(planta(0)).unwrap();

    pulsar_botonera(&mut control, 1, 0);

    assert_eq!(servicio(&control, 1), ServicioDelAscensor::Libre);
    assert_eq!(planta_actual(&control, 1), planta(0));
    assert_eq!(planta_de_destino(&control, 1), None);
}

#[test]
fn si_nadie_pulsa_la_botonera_el_ascensor_queda_libre_tras_la_espera_maxima() {
    let mut control = control_estandar();
    control.llamar_desde_la_planta(planta(0)).unwrap();

    avanzar_pasos(&mut control, PASOS_MAXIMOS_DE_ESPERA_DE_LA_BOTONERA - 1);
    assert_eq!(
        servicio(&control, 1),
        ServicioDelAscensor::EsperandoDestino {
            pasos_esperando: PASOS_MAXIMOS_DE_ESPERA_DE_LA_BOTONERA - 1
        }
    );

    avanzar_pasos(&mut control, 1);
    assert_eq!(servicio(&control, 1), ServicioDelAscensor::Libre);
}

#[test]
fn una_llamada_desde_la_planta_donde_un_ascensor_espera_destino_se_ignora() {
    let mut control = control_estandar();
    control.llamar_desde_la_planta(planta(3)).unwrap();
    avanzar_pasos(&mut control, 3);

    control.llamar_desde_la_planta(planta(3)).unwrap();

    assert_eq!(
        servicio(&control, 1),
        ServicioDelAscensor::EsperandoDestino { pasos_esperando: 0 }
    );
    assert!(esta_libre(&control, 2));
    assert!(esta_libre(&control, 3));
    assert!(control.llamadas_pendientes().is_empty());
    assert_eq!(todos_los_movimientos(&control).len(), 1);
}

#[test]
fn una_llamada_desde_la_planta_de_destino_de_un_viaje_no_se_ignora() {
    let mut control = control_estandar();
    control.llamar_desde_la_planta(planta(0)).unwrap();
    pulsar_botonera(&mut control, 1, 5);

    control.llamar_desde_la_planta(planta(5)).unwrap();

    assert_eq!(
        servicio(&control, 2),
        ServicioDelAscensor::AcudiendoALaLlamada {
            planta_de_la_llamada: planta(5)
        }
    );
}

#[test]
fn pulsar_la_botonera_de_un_ascensor_que_no_espera_destino_devuelve_error() {
    let mut control = control_estandar();
    control.llamar_desde_la_planta(planta(4)).unwrap();

    let pulsar_en_un_ascensor_que_acude =
        control.pulsar_boton_de_la_botonera(ascensor(1), planta(6));
    let pulsar_en_un_ascensor_libre = control.pulsar_boton_de_la_botonera(ascensor(2), planta(6));

    assert_eq!(
        pulsar_en_un_ascensor_que_acude,
        Err(ErrorDelControlDeTrafico::AscensorNoEsperaDestino(ascensor(
            1
        )))
    );
    assert_eq!(
        pulsar_en_un_ascensor_libre,
        Err(ErrorDelControlDeTrafico::AscensorNoEsperaDestino(ascensor(
            2
        )))
    );
    assert_eq!(
        servicio(&control, 1),
        ServicioDelAscensor::AcudiendoALaLlamada {
            planta_de_la_llamada: planta(4)
        }
    );
    assert_eq!(servicio(&control, 2), ServicioDelAscensor::Libre);
    assert_eq!(todos_los_movimientos(&control).len(), 1);
}

#[test]
fn pulsar_la_botonera_con_una_planta_fuera_del_edificio_devuelve_error() {
    let mut control = control_estandar();
    control.llamar_desde_la_planta(planta(0)).unwrap();

    let resultado = control.pulsar_boton_de_la_botonera(ascensor(1), planta(8));

    assert_eq!(
        resultado,
        Err(ErrorDelControlDeTrafico::Edificio(
            ErrorDelEdificio::PlantaFueraDelEdificio(planta(8))
        ))
    );
    assert_eq!(
        servicio(&control, 1),
        ServicioDelAscensor::EsperandoDestino { pasos_esperando: 0 }
    );
    assert_eq!(todos_los_movimientos(&control).len(), 1);
}

#[test]
fn pulsar_la_botonera_de_un_ascensor_inexistente_devuelve_error() {
    let mut control = control_estandar();

    assert_eq!(
        control.pulsar_boton_de_la_botonera(ascensor(4), planta(3)),
        Err(ErrorDelControlDeTrafico::Edificio(
            ErrorDelEdificio::AscensorInexistente(ascensor(4))
        ))
    );
}
