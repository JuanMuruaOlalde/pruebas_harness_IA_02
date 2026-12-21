use std::error::Error;

use pruebas_harness_ia_02::dominio::{
    ErrorDeMarcaDeTiempo, ErrorDelControlDeTrafico, ErrorDelEdificio, ErrorDelHistorico,
    IdentificadorDeAscensor, IdentificadorDePlanta, MarcaDeTiempoUtc,
    MotivoDeConfiguracionInvalida,
};

fn planta(numero_de_planta: i32) -> IdentificadorDePlanta {
    IdentificadorDePlanta::nuevo(numero_de_planta)
}

fn ascensor(numero_de_ascensor: u32) -> IdentificadorDeAscensor {
    IdentificadorDeAscensor::nuevo(numero_de_ascensor)
}

#[test]
fn el_error_de_ascensor_inexistente_se_muestra_con_el_numero_de_ascensor() {
    assert_eq!(
        ErrorDelEdificio::AscensorInexistente(ascensor(4)).to_string(),
        "El ascensor 4 no existe en el edificio"
    );
}

#[test]
fn el_error_de_planta_fuera_del_edificio_se_muestra_con_el_numero_de_planta() {
    assert_eq!(
        ErrorDelEdificio::PlantaFueraDelEdificio(planta(8)).to_string(),
        "La planta 8 está fuera del edificio"
    );
    assert_eq!(
        ErrorDelEdificio::PlantaFueraDelEdificio(planta(-3)).to_string(),
        "La planta -3 está fuera del edificio"
    );
}

#[test]
fn cada_motivo_de_configuracion_invalida_tiene_su_mensaje() {
    assert_eq!(
        MotivoDeConfiguracionInvalida::PlantaMasBajaPorEncimaDeLaMasAlta.to_string(),
        "la planta más baja está por encima de la más alta"
    );
    assert_eq!(
        MotivoDeConfiguracionInvalida::PlantaPrincipalFueraDelRango.to_string(),
        "la planta principal (0) queda fuera del rango de plantas"
    );
    assert_eq!(
        MotivoDeConfiguracionInvalida::SinAscensores.to_string(),
        "el edificio ha de tener al menos un ascensor"
    );
}

#[test]
fn el_error_de_configuracion_invalida_incluye_el_motivo() {
    assert_eq!(
        ErrorDelEdificio::ConfiguracionInvalida(MotivoDeConfiguracionInvalida::SinAscensores)
            .to_string(),
        "La configuración del edificio no es válida: el edificio ha de tener al menos un ascensor"
    );
}

#[test]
fn los_errores_del_historico_se_muestran_con_su_detalle() {
    assert_eq!(
        ErrorDelHistorico::NoSePudoEscribir("/tmp/historico.txt: permiso denegado".to_string())
            .to_string(),
        "No se pudo escribir en el histórico de movimientos: /tmp/historico.txt: permiso denegado"
    );
    assert_eq!(
        ErrorDelHistorico::NoSePudoLeer("/tmp/historico.txt: no existe".to_string()).to_string(),
        "No se pudo leer el histórico de movimientos: /tmp/historico.txt: no existe"
    );
    assert_eq!(
        ErrorDelHistorico::LineaMalFormada {
            numero_de_linea: 3,
            contenido: "abc".to_string(),
        }
        .to_string(),
        "La línea 3 del histórico de movimientos está mal formada: «abc»"
    );
}

#[test]
fn los_errores_del_control_de_trafico_muestran_el_mensaje_del_error_que_envuelven() {
    let error_del_edificio = ErrorDelEdificio::PlantaFueraDelEdificio(planta(8));
    let error_del_historico = ErrorDelHistorico::NoSePudoLeer("detalle".to_string());

    assert_eq!(
        ErrorDelControlDeTrafico::Edificio(error_del_edificio).to_string(),
        error_del_edificio.to_string()
    );
    assert_eq!(
        ErrorDelControlDeTrafico::Historico(error_del_historico.clone()).to_string(),
        error_del_historico.to_string()
    );
}

#[test]
fn el_error_de_ascensor_que_no_espera_destino_se_muestra_con_el_numero_de_ascensor() {
    assert_eq!(
        ErrorDelControlDeTrafico::AscensorNoEsperaDestino(ascensor(1)).to_string(),
        "El ascensor 1 no está esperando a que se pulse su botonera"
    );
}

#[test]
fn los_errores_de_marca_de_tiempo_se_muestran_en_espanol() {
    assert_eq!(
        ErrorDeMarcaDeTiempo::ComponentesInvalidos.to_string(),
        "La fecha y hora indicadas no son válidas"
    );
    assert_eq!(
        ErrorDeMarcaDeTiempo::TextoNoIso8601Utc("hola".to_string()).to_string(),
        "«hola» no es una fecha y hora UTC en formato ISO 8601 (AAAA-MM-DDTHH:MM:SSZ)"
    );
}

#[test]
fn los_errores_que_envuelven_a_otro_no_lo_repiten_como_source() {
    let errores_que_envuelven_a_otro: Vec<Box<dyn Error>> = vec![
        Box::new(ErrorDelEdificio::ConfiguracionInvalida(
            MotivoDeConfiguracionInvalida::SinAscensores,
        )),
        Box::new(ErrorDelControlDeTrafico::Edificio(
            ErrorDelEdificio::AscensorInexistente(ascensor(4)),
        )),
        Box::new(ErrorDelControlDeTrafico::Historico(
            ErrorDelHistorico::NoSePudoLeer("detalle".to_string()),
        )),
    ];

    for error in errores_que_envuelven_a_otro {
        assert!(!error.to_string().is_empty());
        assert!(
            error.source().is_none(),
            "«{error}» no debería tener source"
        );
    }
}

fn leer_una_marca_de_tiempo(texto: &str) -> Result<MarcaDeTiempoUtc, Box<dyn Error>> {
    let marca_de_tiempo = MarcaDeTiempoUtc::desde_texto_iso_8601(texto)?;
    Ok(marca_de_tiempo)
}

fn fallar_con(error: impl Error + 'static) -> Result<(), Box<dyn Error>> {
    Err(error)?
}

#[test]
fn los_errores_del_dominio_se_pueden_propagar_como_box_dyn_error() {
    let error = leer_una_marca_de_tiempo("hola").unwrap_err();
    assert_eq!(
        error.to_string(),
        "«hola» no es una fecha y hora UTC en formato ISO 8601 (AAAA-MM-DDTHH:MM:SSZ)"
    );

    let mensajes: Vec<String> = [
        fallar_con(ErrorDelEdificio::AscensorInexistente(ascensor(4))),
        fallar_con(MotivoDeConfiguracionInvalida::SinAscensores),
        fallar_con(ErrorDelHistorico::NoSePudoLeer("detalle".to_string())),
        fallar_con(ErrorDelControlDeTrafico::AscensorNoEsperaDestino(ascensor(
            2,
        ))),
        fallar_con(ErrorDeMarcaDeTiempo::ComponentesInvalidos),
    ]
    .into_iter()
    .map(|resultado| resultado.unwrap_err().to_string())
    .collect();

    assert_eq!(
        mensajes,
        vec![
            "El ascensor 4 no existe en el edificio",
            "el edificio ha de tener al menos un ascensor",
            "No se pudo leer el histórico de movimientos: detalle",
            "El ascensor 2 no está esperando a que se pulse su botonera",
            "La fecha y hora indicadas no son válidas",
        ]
    );
}
