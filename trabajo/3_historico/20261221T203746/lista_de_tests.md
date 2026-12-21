# Lista de tests

## Tests existentes que cambian (requieren aprobación del usuario)

Cambian porque el ascensor ya no queda libre al llegar a la planta de la llamada: ahora espera la botonera.

- [x] fn una_llamada_desde_la_planta_de_un_ascensor_libre_se_atiende_sin_moverlo()
  - En `tests/control_de_trafico_envio.rs`, ahora con un nuevo nombre: `una_llamada_desde_la_planta_de_un_ascensor_libre_se_atiende_sin_moverlo_y_espera_destino()`.
  - Ahora comprueba que el ascensor no se mueve, deja de estar libre y queda `EsperandoDestino`.
- [x] fn el_ascensor_vuelve_a_estar_libre_al_llegar_a_la_planta_de_la_llamada()
  - En `tests/control_de_trafico_envio.rs`.
  - Se elimina y lo sustituyen `al_llegar_a_la_planta_de_la_llamada_el_ascensor_espera_el_destino_y_no_esta_libre` y `el_ascensor_vuelve_a_estar_libre_al_llegar_al_destino_de_la_persona`.
- [x] fn las_llamadas_pendientes_se_atienden_por_orden_de_llegada_al_quedar_libres_ascensores()
  - En `tests/control_de_trafico_envio.rs`.
  - Se ajusta la preparación: la persona pulsa la botonera y el ascensor queda libre al llegar a su destino.
  - La comprobación del orden de llegada no cambia.
- [x] fn una_llamada_pendiente_registra_su_movimiento_con_la_marca_de_tiempo_de_su_asignacion()
  - En `tests/control_de_trafico_historico.rs`.
  - Se ajusta igual: el ascensor queda libre al terminar el viaje y entonces se le asigna la llamada pendiente.

## Botonera y viaje completo (`tests/control_de_trafico_botonera.rs`)

- [x] fn el_servicio_de_cada_ascensor_se_puede_consultar_a_lo_largo_de_un_viaje()
- [x] fn consultar_el_servicio_de_un_ascensor_inexistente_devuelve_error()
- [x] fn al_llegar_a_la_planta_de_la_llamada_el_ascensor_espera_el_destino_y_no_esta_libre()
- [x] fn pulsar_la_botonera_envia_el_ascensor_al_destino_de_la_persona()
- [x] fn el_ascensor_vuelve_a_estar_libre_al_llegar_al_destino_de_la_persona()
- [x] fn un_ascensor_que_lleva_a_una_persona_no_atiende_otras_llamadas()
- [x] fn las_llamadas_pendientes_se_asignan_al_quedar_libre_un_ascensor_tras_un_viaje()
- [x] fn pulsar_en_la_botonera_la_planta_actual_deja_el_ascensor_libre()
- [x] fn si_nadie_pulsa_la_botonera_el_ascensor_queda_libre_tras_la_espera_maxima()
- [x] fn una_llamada_desde_la_planta_donde_un_ascensor_espera_destino_se_ignora()
- [x] fn una_llamada_desde_la_planta_de_destino_de_un_viaje_no_se_ignora()
- [x] fn pulsar_la_botonera_de_un_ascensor_que_no_espera_destino_devuelve_error()
- [x] fn pulsar_la_botonera_con_una_planta_fuera_del_edificio_devuelve_error()
- [x] fn pulsar_la_botonera_de_un_ascensor_inexistente_devuelve_error()

## Histórico (`tests/control_de_trafico_historico.rs`, `tests/historico_en_archivo.rs`)

- [x] fn pulsar_la_botonera_registra_un_movimiento_con_motivo_llevar_persona()
- [x] fn pulsar_en_la_botonera_la_planta_actual_no_registra_ningun_movimiento()
- [x] fn el_historico_en_archivo_guarda_y_lee_el_motivo_llevar_persona()

## Reposicionamiento (`tests/control_de_trafico_reposicionamiento.rs`)

- [x] fn el_reposicionamiento_no_cuenta_los_movimientos_de_llevar_persona()
- [x] fn el_reposicionamiento_no_mueve_los_ascensores_que_esperan_destino_o_llevan_a_una_persona()

## Observaciones

- Los 4 tests existentes se modificaron con la aprobación explícita del usuario, tal como se describe arriba.
  `el_ascensor_vuelve_a_estar_libre_al_llegar_a_la_planta_de_la_llamada` se eliminó.
- Tests que pasaron a la primera (sin fase RED), porque su comportamiento ya lo había implementado un grupo anterior:
  - `consultar_el_servicio_de_un_ascensor_inexistente_devuelve_error`, `pulsar_la_botonera_de_un_ascensor_inexistente_devuelve_error`
    y `pulsar_la_botonera_de_un_ascensor_que_no_espera_destino_devuelve_error`: la búsqueda del servicio y el error
    `AscensorNoEsperaDestino` se implementaron con el grupo 1, porque `pulsar_boton_de_la_botonera` los necesitaba.
  - `una_llamada_desde_la_planta_de_destino_de_un_viaje_no_se_ignora`: un ascensor que lleva a una persona nunca contó
    como llamada en curso.
  - `pulsar_la_botonera_registra_un_movimiento_con_motivo_llevar_persona` y
    `pulsar_en_la_botonera_la_planta_actual_no_registra_ningun_movimiento`: el registro se implementó en los grupos 1 y 2.
  - `el_historico_en_archivo_guarda_y_lee_el_motivo_llevar_persona`: el texto del motivo en el archivo hizo falta para
    compilar al añadir la variante `LlevarPersona`, porque el `match` es exhaustivo.
  - `el_reposicionamiento_no_cuenta_los_movimientos_de_llevar_persona` y
    `el_reposicionamiento_no_mueve_los_ascensores_que_esperan_destino_o_llevan_a_una_persona`: el reposicionamiento ya
    solo contaba `AtenderLlamada` y solo movía ascensores libres.
