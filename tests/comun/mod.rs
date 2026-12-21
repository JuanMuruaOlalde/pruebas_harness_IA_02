//! Ayudas compartidas por los tests del control de tráfico.
#![allow(dead_code)]

use pruebas_harness_ia_02::adaptadores::{HistoricoEnMemoria, RelojManual};
use pruebas_harness_ia_02::dominio::{
    ControlDeTrafico, Edificio, HistoricoDeMovimientos, IdentificadorDeAscensor,
    IdentificadorDePlanta, MarcaDeTiempoUtc, MotivoDeMovimiento, Movimiento, ServicioDelAscensor,
};

pub type ControlDePrueba = ControlDeTrafico<HistoricoEnMemoria, RelojManual>;

pub fn planta(numero_de_planta: i32) -> IdentificadorDePlanta {
    IdentificadorDePlanta::nuevo(numero_de_planta)
}

pub fn ascensor(numero_de_ascensor: u32) -> IdentificadorDeAscensor {
    IdentificadorDeAscensor::nuevo(numero_de_ascensor)
}

pub fn marca(
    anio: i32,
    mes: u32,
    dia: u32,
    hora: u32,
    minuto: u32,
    segundo: u32,
) -> MarcaDeTiempoUtc {
    MarcaDeTiempoUtc::desde_componentes(anio, mes, dia, hora, minuto, segundo)
        .expect("los componentes son válidos")
}

/// Lunes 21 de diciembre de 2026, a las 08:15:00 UTC.
pub fn lunes_a_las_ocho_y_cuarto() -> MarcaDeTiempoUtc {
    marca(2026, 12, 21, 8, 15, 0)
}

/// Edificio estándar con cada ascensor en la planta indicada (el primero de la lista es el ascensor 1).
pub fn edificio_con_ascensores_en_las_plantas(plantas_de_los_ascensores: [i32; 3]) -> Edificio {
    let mut edificio = Edificio::estandar();
    for (indice, numero_de_planta) in plantas_de_los_ascensores.into_iter().enumerate() {
        let numero_de_ascensor = u32::try_from(indice + 1).expect("hay 3 ascensores");
        edificio
            .indicar_destino_al_ascensor(ascensor(numero_de_ascensor), planta(numero_de_planta))
            .expect("el ascensor y la planta existen");
    }
    let distancia_maxima_en_el_edificio_estandar = 9;
    for _ in 0..distancia_maxima_en_el_edificio_estandar {
        edificio.avanzar_un_paso();
    }
    edificio
}

pub fn control_con_ascensores_en_las_plantas(
    plantas_de_los_ascensores: [i32; 3],
    reloj: RelojManual,
) -> ControlDePrueba {
    ControlDeTrafico::nuevo(
        edificio_con_ascensores_en_las_plantas(plantas_de_los_ascensores),
        HistoricoEnMemoria::nuevo(),
        reloj,
    )
}

pub fn control_estandar() -> ControlDePrueba {
    control_con_ascensores_en_las_plantas(
        [0, 0, 0],
        RelojManual::nuevo(lunes_a_las_ocho_y_cuarto()),
    )
}

pub fn planta_actual(control: &ControlDePrueba, numero_de_ascensor: u32) -> IdentificadorDePlanta {
    control
        .edificio()
        .planta_actual_del_ascensor(ascensor(numero_de_ascensor))
        .expect("el ascensor existe")
}

pub fn planta_de_destino(
    control: &ControlDePrueba,
    numero_de_ascensor: u32,
) -> Option<IdentificadorDePlanta> {
    control
        .edificio()
        .planta_de_destino_del_ascensor(ascensor(numero_de_ascensor))
        .expect("el ascensor existe")
}

pub fn esta_libre(control: &ControlDePrueba, numero_de_ascensor: u32) -> bool {
    control
        .ascensor_esta_libre(ascensor(numero_de_ascensor))
        .expect("el ascensor existe")
}

pub fn avanzar_pasos(control: &mut ControlDePrueba, numero_de_pasos: u32) {
    for _ in 0..numero_de_pasos {
        control
            .avanzar_un_paso()
            .expect("el histórico en memoria no falla");
    }
}

pub fn control_con_historico(
    plantas_de_los_ascensores: [i32; 3],
    historico: HistoricoEnMemoria,
    reloj: RelojManual,
) -> ControlDePrueba {
    ControlDeTrafico::nuevo(
        edificio_con_ascensores_en_las_plantas(plantas_de_los_ascensores),
        historico,
        reloj,
    )
}

pub fn llamada_atendida(
    marca_de_tiempo: MarcaDeTiempoUtc,
    planta_de_la_llamada: i32,
) -> Movimiento {
    Movimiento {
        marca_de_tiempo,
        ascensor: ascensor(1),
        planta_de_origen: planta(0),
        planta_de_destino: planta(planta_de_la_llamada),
        motivo: MotivoDeMovimiento::AtenderLlamada,
    }
}

pub fn historico_con(movimientos: impl IntoIterator<Item = Movimiento>) -> HistoricoEnMemoria {
    let mut historico = HistoricoEnMemoria::nuevo();
    for movimiento in movimientos {
        historico
            .registrar(movimiento)
            .expect("el histórico en memoria no falla");
    }
    historico
}

pub fn todos_los_movimientos(control: &ControlDePrueba) -> Vec<Movimiento> {
    control
        .historico()
        .movimientos_entre(marca(2000, 1, 1, 0, 0, 0), marca(2100, 1, 1, 0, 0, 0))
        .expect("el histórico en memoria no falla")
}

pub fn servicio(control: &ControlDePrueba, numero_de_ascensor: u32) -> ServicioDelAscensor {
    control
        .servicio_del_ascensor(ascensor(numero_de_ascensor))
        .expect("el ascensor existe")
}

pub fn pulsar_botonera(
    control: &mut ControlDePrueba,
    numero_de_ascensor: u32,
    numero_de_planta: i32,
) {
    control
        .pulsar_boton_de_la_botonera(ascensor(numero_de_ascensor), planta(numero_de_planta))
        .expect("el ascensor espera destino y la planta existe");
}
