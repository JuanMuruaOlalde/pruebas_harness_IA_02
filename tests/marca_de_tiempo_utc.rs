use pruebas_harness_ia_02::dominio::{DiaDeLaSemana, ErrorDeMarcaDeTiempo, MarcaDeTiempoUtc};

fn marca(anio: i32, mes: u32, dia: u32, hora: u32, minuto: u32, segundo: u32) -> MarcaDeTiempoUtc {
    MarcaDeTiempoUtc::desde_componentes(anio, mes, dia, hora, minuto, segundo)
        .expect("los componentes son válidos")
}

#[test]
fn una_marca_de_tiempo_creada_desde_componentes_devuelve_esos_componentes() {
    let marca_de_tiempo = marca(2026, 12, 21, 19, 11, 26);

    assert_eq!(marca_de_tiempo.anio(), 2026);
    assert_eq!(marca_de_tiempo.mes(), 12);
    assert_eq!(marca_de_tiempo.dia(), 21);
    assert_eq!(marca_de_tiempo.hora_del_dia(), 19);
    assert_eq!(marca_de_tiempo.minuto(), 11);
    assert_eq!(marca_de_tiempo.segundo(), 26);
}

#[test]
fn crear_una_marca_de_tiempo_con_componentes_invalidos_devuelve_error() {
    let componentes_invalidos = [
        (2026, 13, 1, 0, 0, 0),
        (2026, 0, 1, 0, 0, 0),
        (2026, 2, 30, 0, 0, 0),
        (2026, 12, 21, 24, 0, 0),
        (2026, 12, 21, 10, 60, 0),
        (2026, 12, 21, 10, 0, 60),
    ];

    for (anio, mes, dia, hora, minuto, segundo) in componentes_invalidos {
        assert_eq!(
            MarcaDeTiempoUtc::desde_componentes(anio, mes, dia, hora, minuto, segundo),
            Err(ErrorDeMarcaDeTiempo::ComponentesInvalidos),
            "{anio}-{mes}-{dia} {hora}:{minuto}:{segundo} debería ser inválido"
        );
    }
}

#[test]
fn la_marca_de_tiempo_se_escribe_en_formato_iso_8601_utc() {
    assert_eq!(
        marca(2026, 12, 21, 19, 11, 26).a_texto_iso_8601(),
        "2026-12-21T19:11:26Z"
    );
    assert_eq!(
        marca(2027, 1, 5, 8, 3, 9).a_texto_iso_8601(),
        "2027-01-05T08:03:09Z"
    );
}

#[test]
fn la_marca_de_tiempo_se_lee_desde_texto_iso_8601_utc() {
    assert_eq!(
        MarcaDeTiempoUtc::desde_texto_iso_8601("2026-12-21T19:11:26Z"),
        Ok(marca(2026, 12, 21, 19, 11, 26))
    );
}

#[test]
fn leer_un_texto_que_no_es_iso_8601_utc_devuelve_error() {
    let textos_invalidos = [
        "",
        "hola",
        "2026-12-21",
        "2026-12-21 19:11:26",
        "2026-12-21T19:11:26",
        "2026-12-21T19:11:26+01:00",
        "2026-13-21T19:11:26Z",
    ];

    for texto in textos_invalidos {
        assert_eq!(
            MarcaDeTiempoUtc::desde_texto_iso_8601(texto),
            Err(ErrorDeMarcaDeTiempo::TextoNoIso8601Utc(texto.to_string())),
            "«{texto}» no debería aceptarse"
        );
    }
}

#[test]
fn el_dia_de_la_semana_se_calcula_correctamente() {
    let dias_de_una_semana = [
        (21, DiaDeLaSemana::Lunes),
        (22, DiaDeLaSemana::Martes),
        (23, DiaDeLaSemana::Miercoles),
        (24, DiaDeLaSemana::Jueves),
        (25, DiaDeLaSemana::Viernes),
        (26, DiaDeLaSemana::Sabado),
        (27, DiaDeLaSemana::Domingo),
    ];

    for (dia_de_diciembre, dia_de_la_semana_esperado) in dias_de_una_semana {
        assert_eq!(
            marca(2026, 12, dia_de_diciembre, 12, 0, 0).dia_de_la_semana(),
            dia_de_la_semana_esperado
        );
    }
}

#[test]
fn la_hora_del_dia_se_obtiene_de_la_marca_de_tiempo() {
    assert_eq!(marca(2026, 12, 21, 0, 0, 0).hora_del_dia(), 0);
    assert_eq!(marca(2026, 12, 21, 8, 59, 59).hora_del_dia(), 8);
    assert_eq!(marca(2026, 12, 21, 23, 30, 0).hora_del_dia(), 23);
}

#[test]
fn restar_dias_a_una_marca_de_tiempo_cruza_meses_y_anios() {
    assert_eq!(
        marca(2026, 12, 21, 8, 15, 0).restar_dias(30),
        marca(2026, 11, 21, 8, 15, 0)
    );
    assert_eq!(
        marca(2027, 1, 10, 8, 15, 0).restar_dias(30),
        marca(2026, 12, 11, 8, 15, 0)
    );
}

#[test]
fn las_marcas_de_tiempo_se_ordenan_cronologicamente() {
    let mut marcas = vec![
        marca(2026, 12, 21, 19, 11, 26),
        marca(2025, 1, 1, 0, 0, 0),
        marca(2026, 12, 21, 19, 11, 25),
    ];

    marcas.sort();

    assert_eq!(
        marcas,
        vec![
            marca(2025, 1, 1, 0, 0, 0),
            marca(2026, 12, 21, 19, 11, 25),
            marca(2026, 12, 21, 19, 11, 26),
        ]
    );
    assert!(marca(2025, 1, 1, 0, 0, 0) < marca(2026, 1, 1, 0, 0, 0));
}
