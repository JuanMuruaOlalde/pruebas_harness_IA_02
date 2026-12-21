# Lista de tests

## Mensajes de error (`tests/mensajes_de_error.rs`)

- [x] fn el_error_de_ascensor_inexistente_se_muestra_con_el_numero_de_ascensor()
- [x] fn el_error_de_planta_fuera_del_edificio_se_muestra_con_el_numero_de_planta()
- [x] fn cada_motivo_de_configuracion_invalida_tiene_su_mensaje()
- [x] fn el_error_de_configuracion_invalida_incluye_el_motivo()
- [x] fn los_errores_del_historico_se_muestran_con_su_detalle()
- [x] fn los_errores_del_control_de_trafico_muestran_el_mensaje_del_error_que_envuelven()
- [x] fn el_error_de_ascensor_que_no_espera_destino_se_muestra_con_el_numero_de_ascensor()
- [x] fn los_errores_de_marca_de_tiempo_se_muestran_en_espanol()
- [x] fn los_errores_que_envuelven_a_otro_no_lo_repiten_como_source()
- [x] fn los_errores_del_dominio_se_pueden_propagar_como_box_dyn_error()

## Observaciones

- Los 10 tests se escribieron en un solo grupo. Para que compilaran, `Display` se implementó con `todo!()`
  y todos fallaron (RED) antes de escribir los mensajes.
- `los_errores_que_envuelven_a_otro_no_lo_repiten_como_source` depende de la implementación por defecto de
  `Error::source()`, que devuelve `None`. Falló en RED solo porque el test formatea el mensaje.
