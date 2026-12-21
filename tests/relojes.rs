use pruebas_harness_ia_02::adaptadores::{RelojDelSistema, RelojManual};
use pruebas_harness_ia_02::dominio::{MarcaDeTiempoUtc, Reloj};

fn marca(anio: i32, mes: u32, dia: u32, hora: u32, minuto: u32, segundo: u32) -> MarcaDeTiempoUtc {
    MarcaDeTiempoUtc::desde_componentes(anio, mes, dia, hora, minuto, segundo)
        .expect("los componentes son válidos")
}

#[test]
fn el_reloj_manual_devuelve_la_marca_de_tiempo_fijada() {
    let reloj = RelojManual::nuevo(marca(2026, 12, 21, 8, 0, 0));
    assert_eq!(reloj.ahora(), marca(2026, 12, 21, 8, 0, 0));

    reloj.fijar(marca(2027, 3, 1, 17, 45, 0));

    assert_eq!(reloj.ahora(), marca(2027, 3, 1, 17, 45, 0));
}

#[test]
fn el_reloj_manual_avanza_los_segundos_indicados() {
    let reloj = RelojManual::nuevo(marca(2026, 12, 31, 23, 59, 30));
    let clon_del_reloj = reloj.clone();

    reloj.avanzar_segundos(45);

    assert_eq!(reloj.ahora(), marca(2027, 1, 1, 0, 0, 15));
    assert_eq!(clon_del_reloj.ahora(), marca(2027, 1, 1, 0, 0, 15));
}

#[test]
fn el_reloj_del_sistema_devuelve_una_marca_de_tiempo_actual() {
    let reloj = RelojDelSistema;

    let ahora = reloj.ahora();

    assert!(ahora > marca(2026, 1, 1, 0, 0, 0));
    assert!(ahora < marca(2200, 1, 1, 0, 0, 0));
}
