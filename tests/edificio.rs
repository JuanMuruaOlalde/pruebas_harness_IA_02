use pruebas_harness_ia_02::dominio::{
    Edificio, ErrorDelEdificio, IdentificadorDeAscensor, IdentificadorDePlanta,
    MotivoDeConfiguracionInvalida, SentidoDeMovimiento,
};

fn planta(numero_de_planta: i32) -> IdentificadorDePlanta {
    IdentificadorDePlanta::nuevo(numero_de_planta)
}

fn ascensor(numero_de_ascensor: u32) -> IdentificadorDeAscensor {
    IdentificadorDeAscensor::nuevo(numero_de_ascensor)
}

// ---------------------------------------------------------------- Edificio

#[test]
fn el_edificio_estandar_tiene_plantas_desde_menos_dos_hasta_siete() {
    let edificio = Edificio::estandar();

    assert_eq!(edificio.planta_mas_baja(), planta(-2));
    assert_eq!(edificio.planta_mas_alta(), planta(7));
}

#[test]
fn el_edificio_estandar_tiene_tres_ascensores_numerados_desde_uno() {
    let edificio = Edificio::estandar();

    assert_eq!(
        edificio.identificadores_de_ascensores(),
        vec![ascensor(1), ascensor(2), ascensor(3)]
    );
}

#[test]
fn crear_edificio_con_planta_mas_baja_por_encima_de_la_mas_alta_devuelve_error() {
    let resultado = Edificio::nuevo(planta(3), planta(-1), 2);

    assert_eq!(
        resultado,
        Err(ErrorDelEdificio::ConfiguracionInvalida(
            MotivoDeConfiguracionInvalida::PlantaMasBajaPorEncimaDeLaMasAlta
        ))
    );
}

#[test]
fn crear_edificio_sin_la_planta_principal_en_el_rango_devuelve_error() {
    let todas_por_encima = Edificio::nuevo(planta(1), planta(5), 2);
    let todas_por_debajo = Edificio::nuevo(planta(-5), planta(-1), 2);

    let error_esperado = Err(ErrorDelEdificio::ConfiguracionInvalida(
        MotivoDeConfiguracionInvalida::PlantaPrincipalFueraDelRango,
    ));
    assert_eq!(todas_por_encima, error_esperado);
    assert_eq!(todas_por_debajo, error_esperado);
}

#[test]
fn crear_edificio_sin_ascensores_devuelve_error() {
    let resultado = Edificio::nuevo(planta(-2), planta(7), 0);

    assert_eq!(
        resultado,
        Err(ErrorDelEdificio::ConfiguracionInvalida(
            MotivoDeConfiguracionInvalida::SinAscensores
        ))
    );
}

#[test]
fn el_edificio_contiene_las_plantas_de_sus_extremos_y_no_las_de_fuera() {
    let edificio = Edificio::estandar();

    assert!(edificio.contiene_la_planta(planta(-2)));
    assert!(edificio.contiene_la_planta(planta(0)));
    assert!(edificio.contiene_la_planta(planta(7)));
    assert!(!edificio.contiene_la_planta(planta(-3)));
    assert!(!edificio.contiene_la_planta(planta(8)));
}

// ------------------------------------------------- Estado inicial y consultas

#[test]
fn al_crear_el_edificio_todos_los_ascensores_estan_en_la_planta_principal() {
    let edificio = Edificio::estandar();

    for identificador_de_ascensor in edificio.identificadores_de_ascensores() {
        assert_eq!(
            edificio.planta_actual_del_ascensor(identificador_de_ascensor),
            Ok(IdentificadorDePlanta::PLANTA_PRINCIPAL)
        );
    }
}

#[test]
fn al_crear_el_edificio_ningun_ascensor_tiene_destino_y_todos_estan_parados() {
    let edificio = Edificio::estandar();

    for identificador_de_ascensor in edificio.identificadores_de_ascensores() {
        assert_eq!(
            edificio.planta_de_destino_del_ascensor(identificador_de_ascensor),
            Ok(None)
        );
        assert_eq!(
            edificio.sentido_de_movimiento_del_ascensor(identificador_de_ascensor),
            Ok(SentidoDeMovimiento::Parado)
        );
    }
}

#[test]
fn consultar_un_ascensor_inexistente_devuelve_error() {
    let edificio = Edificio::estandar();

    for identificador_inexistente in [ascensor(0), ascensor(4)] {
        let error_esperado = ErrorDelEdificio::AscensorInexistente(identificador_inexistente);
        assert_eq!(
            edificio.planta_actual_del_ascensor(identificador_inexistente),
            Err(error_esperado)
        );
        assert_eq!(
            edificio.planta_de_destino_del_ascensor(identificador_inexistente),
            Err(error_esperado)
        );
        assert_eq!(
            edificio.sentido_de_movimiento_del_ascensor(identificador_inexistente),
            Err(error_esperado)
        );
    }
}

// ---------------------------------------------------------------- Movimiento

fn avanzar_pasos(edificio: &mut Edificio, numero_de_pasos: u32) {
    for _ in 0..numero_de_pasos {
        edificio.avanzar_un_paso();
    }
}

fn planta_actual(edificio: &Edificio, numero_de_ascensor: u32) -> IdentificadorDePlanta {
    edificio
        .planta_actual_del_ascensor(ascensor(numero_de_ascensor))
        .expect("el ascensor existe en el edificio estándar")
}

#[test]
fn indicar_un_destino_no_mueve_el_ascensor_hasta_avanzar_la_simulacion() {
    let mut edificio = Edificio::estandar();

    edificio
        .indicar_destino_al_ascensor(ascensor(1), planta(5))
        .unwrap();

    assert_eq!(planta_actual(&edificio, 1), planta(0));
    assert_eq!(
        edificio.planta_de_destino_del_ascensor(ascensor(1)),
        Ok(Some(planta(5)))
    );
}

#[test]
fn indicar_un_destino_por_encima_pone_el_ascensor_subiendo() {
    let mut edificio = Edificio::estandar();

    edificio
        .indicar_destino_al_ascensor(ascensor(1), planta(3))
        .unwrap();

    assert_eq!(
        edificio.sentido_de_movimiento_del_ascensor(ascensor(1)),
        Ok(SentidoDeMovimiento::Subiendo)
    );
}

#[test]
fn indicar_un_destino_por_debajo_pone_el_ascensor_bajando() {
    let mut edificio = Edificio::estandar();

    edificio
        .indicar_destino_al_ascensor(ascensor(1), planta(-2))
        .unwrap();

    assert_eq!(
        edificio.sentido_de_movimiento_del_ascensor(ascensor(1)),
        Ok(SentidoDeMovimiento::Bajando)
    );
}

#[test]
fn avanzar_un_paso_mueve_el_ascensor_una_planta_hacia_su_destino() {
    let mut edificio = Edificio::estandar();
    edificio
        .indicar_destino_al_ascensor(ascensor(1), planta(5))
        .unwrap();
    edificio
        .indicar_destino_al_ascensor(ascensor(2), planta(-2))
        .unwrap();

    edificio.avanzar_un_paso();

    assert_eq!(planta_actual(&edificio, 1), planta(1));
    assert_eq!(planta_actual(&edificio, 2), planta(-1));
}

#[test]
fn el_ascensor_llega_a_su_destino_y_queda_parado_sin_destino() {
    let mut edificio = Edificio::estandar();
    edificio
        .indicar_destino_al_ascensor(ascensor(1), planta(5))
        .unwrap();

    avanzar_pasos(&mut edificio, 5);

    assert_eq!(planta_actual(&edificio, 1), planta(5));
    assert_eq!(
        edificio.planta_de_destino_del_ascensor(ascensor(1)),
        Ok(None)
    );
    assert_eq!(
        edificio.sentido_de_movimiento_del_ascensor(ascensor(1)),
        Ok(SentidoDeMovimiento::Parado)
    );
}

#[test]
fn un_ascensor_parado_no_se_mueve_al_avanzar_la_simulacion() {
    let mut edificio = Edificio::estandar();
    edificio
        .indicar_destino_al_ascensor(ascensor(1), planta(2))
        .unwrap();
    avanzar_pasos(&mut edificio, 2);

    avanzar_pasos(&mut edificio, 3);

    assert_eq!(planta_actual(&edificio, 1), planta(2));
    assert_eq!(
        edificio.sentido_de_movimiento_del_ascensor(ascensor(1)),
        Ok(SentidoDeMovimiento::Parado)
    );
}

#[test]
fn indicar_como_destino_la_planta_actual_deja_el_ascensor_parado() {
    let mut edificio = Edificio::estandar();

    edificio
        .indicar_destino_al_ascensor(ascensor(1), planta(0))
        .unwrap();

    assert_eq!(
        edificio.planta_de_destino_del_ascensor(ascensor(1)),
        Ok(None)
    );
    assert_eq!(
        edificio.sentido_de_movimiento_del_ascensor(ascensor(1)),
        Ok(SentidoDeMovimiento::Parado)
    );
    edificio.avanzar_un_paso();
    assert_eq!(planta_actual(&edificio, 1), planta(0));
}

#[test]
fn indicar_un_nuevo_destino_en_movimiento_sustituye_el_anterior() {
    let mut edificio = Edificio::estandar();
    edificio
        .indicar_destino_al_ascensor(ascensor(1), planta(5))
        .unwrap();
    avanzar_pasos(&mut edificio, 2);

    edificio
        .indicar_destino_al_ascensor(ascensor(1), planta(-1))
        .unwrap();

    assert_eq!(
        edificio.planta_de_destino_del_ascensor(ascensor(1)),
        Ok(Some(planta(-1)))
    );
    assert_eq!(
        edificio.sentido_de_movimiento_del_ascensor(ascensor(1)),
        Ok(SentidoDeMovimiento::Bajando)
    );
    avanzar_pasos(&mut edificio, 3);
    assert_eq!(planta_actual(&edificio, 1), planta(-1));
    assert_eq!(
        edificio.planta_de_destino_del_ascensor(ascensor(1)),
        Ok(None)
    );
}

#[test]
fn mover_un_ascensor_no_afecta_a_los_demas_ascensores() {
    let mut edificio = Edificio::estandar();
    edificio
        .indicar_destino_al_ascensor(ascensor(1), planta(5))
        .unwrap();

    avanzar_pasos(&mut edificio, 5);

    assert_eq!(planta_actual(&edificio, 1), planta(5));
    for numero_de_otro_ascensor in [2, 3] {
        assert_eq!(planta_actual(&edificio, numero_de_otro_ascensor), planta(0));
        assert_eq!(
            edificio.planta_de_destino_del_ascensor(ascensor(numero_de_otro_ascensor)),
            Ok(None)
        );
    }
}

#[test]
fn varios_ascensores_se_mueven_a_la_vez_hacia_destinos_distintos() {
    let mut edificio = Edificio::estandar();
    edificio
        .indicar_destino_al_ascensor(ascensor(2), planta(-2))
        .unwrap();
    edificio
        .indicar_destino_al_ascensor(ascensor(3), planta(7))
        .unwrap();

    avanzar_pasos(&mut edificio, 2);

    assert_eq!(planta_actual(&edificio, 1), planta(0));
    assert_eq!(planta_actual(&edificio, 2), planta(-2));
    assert_eq!(planta_actual(&edificio, 3), planta(2));
    assert_eq!(
        edificio.sentido_de_movimiento_del_ascensor(ascensor(2)),
        Ok(SentidoDeMovimiento::Parado)
    );
    assert_eq!(
        edificio.sentido_de_movimiento_del_ascensor(ascensor(3)),
        Ok(SentidoDeMovimiento::Subiendo)
    );

    avanzar_pasos(&mut edificio, 5);

    assert_eq!(planta_actual(&edificio, 2), planta(-2));
    assert_eq!(planta_actual(&edificio, 3), planta(7));
}

#[test]
fn un_ascensor_puede_ir_de_la_planta_mas_baja_a_la_mas_alta() {
    let mut edificio = Edificio::estandar();
    edificio
        .indicar_destino_al_ascensor(ascensor(1), planta(-2))
        .unwrap();
    avanzar_pasos(&mut edificio, 2);
    assert_eq!(planta_actual(&edificio, 1), planta(-2));

    edificio
        .indicar_destino_al_ascensor(ascensor(1), planta(7))
        .unwrap();
    avanzar_pasos(&mut edificio, 9);

    assert_eq!(planta_actual(&edificio, 1), planta(7));
    assert_eq!(
        edificio.planta_de_destino_del_ascensor(ascensor(1)),
        Ok(None)
    );
}

// ---------------------------------------------------------- Errores al mover

#[test]
fn mover_un_ascensor_inexistente_devuelve_error() {
    let mut edificio = Edificio::estandar();

    for identificador_inexistente in [ascensor(0), ascensor(4)] {
        assert_eq!(
            edificio.indicar_destino_al_ascensor(identificador_inexistente, planta(3)),
            Err(ErrorDelEdificio::AscensorInexistente(
                identificador_inexistente
            ))
        );
    }
}

#[test]
fn mover_a_una_planta_por_encima_del_edificio_devuelve_error() {
    let mut edificio = Edificio::estandar();

    assert_eq!(
        edificio.indicar_destino_al_ascensor(ascensor(1), planta(8)),
        Err(ErrorDelEdificio::PlantaFueraDelEdificio(planta(8)))
    );
}

#[test]
fn mover_a_una_planta_por_debajo_del_edificio_devuelve_error() {
    let mut edificio = Edificio::estandar();

    assert_eq!(
        edificio.indicar_destino_al_ascensor(ascensor(1), planta(-3)),
        Err(ErrorDelEdificio::PlantaFueraDelEdificio(planta(-3)))
    );
}

#[test]
fn un_destino_fuera_del_edificio_no_modifica_el_estado_del_ascensor() {
    let mut edificio = Edificio::estandar();
    edificio
        .indicar_destino_al_ascensor(ascensor(1), planta(4))
        .unwrap();
    edificio.avanzar_un_paso();
    let edificio_antes_del_error = edificio.clone();

    let resultado = edificio.indicar_destino_al_ascensor(ascensor(1), planta(20));

    assert!(resultado.is_err());
    assert_eq!(edificio, edificio_antes_del_error);
    assert_eq!(
        edificio.planta_de_destino_del_ascensor(ascensor(1)),
        Ok(Some(planta(4)))
    );
}

// -------------------------------------------------------- Tests adicionales

#[test]
fn crear_edificio_con_configuracion_valida_tiene_las_plantas_y_ascensores_indicados() {
    let edificio = Edificio::nuevo(planta(0), planta(4), 2).expect("la configuración es válida");

    assert_eq!(edificio.planta_mas_baja(), planta(0));
    assert_eq!(edificio.planta_mas_alta(), planta(4));
    assert_eq!(
        edificio.identificadores_de_ascensores(),
        vec![ascensor(1), ascensor(2)]
    );
    assert_eq!(
        edificio.planta_actual_del_ascensor(ascensor(2)),
        Ok(IdentificadorDePlanta::PLANTA_PRINCIPAL)
    );
}
