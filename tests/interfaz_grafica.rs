mod comun;

use comun::*;
use pruebas_harness_ia_02::adaptadores::interfaz_grafica::{
    AccionDelUsuario, SimuladorDeLaInterfaz, VistaDeUnAscensor,
};
use pruebas_harness_ia_02::adaptadores::{HistoricoEnMemoria, RelojManual};
use pruebas_harness_ia_02::dominio::{SentidoDeMovimiento, ServicioDelAscensor};

type SimuladorDePrueba = SimuladorDeLaInterfaz<HistoricoEnMemoria, RelojManual>;

fn simulador_con_ascensores_en_las_plantas(
    plantas_de_los_ascensores: [i32; 3],
) -> SimuladorDePrueba {
    SimuladorDeLaInterfaz::nuevo(control_con_ascensores_en_las_plantas(
        plantas_de_los_ascensores,
        RelojManual::nuevo(lunes_a_las_ocho_y_cuarto()),
    ))
}

fn simulador_estandar() -> SimuladorDePrueba {
    simulador_con_ascensores_en_las_plantas([0, 0, 0])
}

fn vista_del_ascensor(simulador: &SimuladorDePrueba, numero_de_ascensor: u32) -> VistaDeUnAscensor {
    simulador
        .vista()
        .ascensores
        .into_iter()
        .find(|vista| vista.identificador == ascensor(numero_de_ascensor))
        .expect("el ascensor aparece en la vista")
}

fn llamar(simulador: &mut SimuladorDePrueba, numero_de_planta: i32) {
    simulador.ejecutar(AccionDelUsuario::PulsarBotonDeLlamada(planta(
        numero_de_planta,
    )));
}

fn pulsar_en_la_botonera(
    simulador: &mut SimuladorDePrueba,
    numero_de_ascensor: u32,
    numero_de_planta: i32,
) {
    simulador.ejecutar(AccionDelUsuario::PulsarBotonDeLaBotonera(
        ascensor(numero_de_ascensor),
        planta(numero_de_planta),
    ));
}

fn avanzar(simulador: &mut SimuladorDePrueba, numero_de_pasos: u32) {
    for _ in 0..numero_de_pasos {
        simulador.ejecutar(AccionDelUsuario::AvanzarUnPaso);
    }
}

#[test]
fn la_vista_muestra_las_plantas_de_la_mas_alta_a_la_mas_baja() {
    let simulador = simulador_estandar();

    assert_eq!(
        simulador.vista().plantas_de_la_mas_alta_a_la_mas_baja,
        [7, 6, 5, 4, 3, 2, 1, 0, -1, -2].map(planta).to_vec()
    );
}

#[test]
fn la_vista_muestra_la_planta_actual_de_cada_ascensor() {
    let simulador = simulador_con_ascensores_en_las_plantas([0, 3, -2]);

    let vista = simulador.vista();

    let identificadores_y_plantas: Vec<_> = vista
        .ascensores
        .iter()
        .map(|ascensor| (ascensor.identificador, ascensor.planta_actual))
        .collect();
    assert_eq!(
        identificadores_y_plantas,
        vec![
            (ascensor(1), planta(0)),
            (ascensor(2), planta(3)),
            (ascensor(3), planta(-2)),
        ]
    );
}

#[test]
fn la_vista_muestra_el_destino_y_el_sentido_de_cada_ascensor() {
    let mut simulador = simulador_con_ascensores_en_las_plantas([0, 6, 0]);

    llamar(&mut simulador, 4);
    llamar(&mut simulador, 2);

    let ascensor_que_baja = vista_del_ascensor(&simulador, 2);
    assert_eq!(ascensor_que_baja.planta_de_destino, Some(planta(4)));
    assert_eq!(
        ascensor_que_baja.sentido_de_movimiento,
        SentidoDeMovimiento::Bajando
    );
    let ascensor_que_sube = vista_del_ascensor(&simulador, 1);
    assert_eq!(ascensor_que_sube.planta_de_destino, Some(planta(2)));
    assert_eq!(
        ascensor_que_sube.sentido_de_movimiento,
        SentidoDeMovimiento::Subiendo
    );
    let ascensor_parado = vista_del_ascensor(&simulador, 3);
    assert_eq!(ascensor_parado.planta_de_destino, None);
    assert_eq!(
        ascensor_parado.sentido_de_movimiento,
        SentidoDeMovimiento::Parado
    );
}

#[test]
fn la_vista_describe_el_servicio_de_cada_ascensor_en_espanol() {
    let mut simulador = simulador_estandar();
    assert_eq!(
        vista_del_ascensor(&simulador, 1).descripcion_del_servicio,
        "Libre"
    );

    llamar(&mut simulador, 3);
    assert_eq!(
        vista_del_ascensor(&simulador, 1).descripcion_del_servicio,
        "Acudiendo a la planta 3"
    );

    avanzar(&mut simulador, 3);
    assert_eq!(
        vista_del_ascensor(&simulador, 1).descripcion_del_servicio,
        "Esperando que se pulse la botonera"
    );

    pulsar_en_la_botonera(&mut simulador, 1, 5);
    assert_eq!(
        vista_del_ascensor(&simulador, 1).descripcion_del_servicio,
        "Llevando a una persona a la planta 5"
    );
}

#[test]
fn pulsar_el_boton_de_llamada_de_una_planta_envia_un_ascensor() {
    let mut simulador = simulador_estandar();

    llamar(&mut simulador, 5);

    let vista = vista_del_ascensor(&simulador, 1);
    assert_eq!(vista.planta_de_destino, Some(planta(5)));
    assert_eq!(
        vista.servicio,
        ServicioDelAscensor::AcudiendoALaLlamada {
            planta_de_la_llamada: planta(5)
        }
    );
}

#[test]
fn la_vista_muestra_las_llamadas_pendientes() {
    let mut simulador = simulador_estandar();
    llamar(&mut simulador, 5);
    llamar(&mut simulador, 6);
    llamar(&mut simulador, 7);

    llamar(&mut simulador, -2);
    llamar(&mut simulador, -1);

    assert_eq!(
        simulador.vista().plantas_con_llamada_pendiente,
        vec![planta(-2), planta(-1)]
    );
}

#[test]
fn la_botonera_solo_esta_habilitada_en_el_ascensor_que_espera_destino() {
    let mut simulador = simulador_estandar();

    llamar(&mut simulador, 0);
    llamar(&mut simulador, 5);

    let botoneras_habilitadas: Vec<bool> = simulador
        .vista()
        .ascensores
        .iter()
        .map(|ascensor| ascensor.botonera_habilitada)
        .collect();
    assert_eq!(botoneras_habilitadas, vec![true, false, false]);
}

#[test]
fn pulsar_un_boton_de_la_botonera_lleva_el_ascensor_a_esa_planta() {
    let mut simulador = simulador_estandar();
    llamar(&mut simulador, 0);

    pulsar_en_la_botonera(&mut simulador, 1, 6);

    let vista = vista_del_ascensor(&simulador, 1);
    assert_eq!(vista.planta_de_destino, Some(planta(6)));
    assert_eq!(
        vista.servicio,
        ServicioDelAscensor::LlevandoALaPersona {
            planta_de_destino: planta(6)
        }
    );
    assert!(!vista.botonera_habilitada);
}

#[test]
fn avanzar_un_paso_mueve_los_ascensores_y_cuenta_los_pasos() {
    let mut simulador = simulador_estandar();
    llamar(&mut simulador, 5);
    assert_eq!(simulador.vista().pasos_simulados, 0);

    avanzar(&mut simulador, 2);

    assert_eq!(vista_del_ascensor(&simulador, 1).planta_actual, planta(2));
    assert_eq!(simulador.vista().pasos_simulados, 2);
}

#[test]
fn el_avance_automatico_empieza_activo_y_se_puede_pausar_y_reanudar() {
    let mut simulador = simulador_estandar();
    assert!(simulador.vista().avance_automatico_activo);

    simulador.ejecutar(AccionDelUsuario::PausarOReanudarElAvanceAutomatico);
    assert!(!simulador.vista().avance_automatico_activo);

    simulador.ejecutar(AccionDelUsuario::PausarOReanudarElAvanceAutomatico);
    assert!(simulador.vista().avance_automatico_activo);
}

#[test]
fn un_error_de_una_accion_se_muestra_como_mensaje_legible() {
    let mut simulador = simulador_estandar();

    pulsar_en_la_botonera(&mut simulador, 1, 5);
    assert_eq!(
        simulador.vista().ultimo_mensaje_de_error,
        Some("El ascensor 1 no está esperando a que se pulse su botonera".to_string())
    );

    llamar(&mut simulador, 8);
    assert_eq!(
        simulador.vista().ultimo_mensaje_de_error,
        Some("La planta 8 está fuera del edificio".to_string())
    );
}

#[test]
fn una_accion_correcta_borra_el_mensaje_de_error_anterior() {
    let mut simulador = simulador_estandar();
    llamar(&mut simulador, 8);
    assert!(simulador.vista().ultimo_mensaje_de_error.is_some());

    avanzar(&mut simulador, 1);

    assert_eq!(simulador.vista().ultimo_mensaje_de_error, None);
}
