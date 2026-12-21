# Lista de tests

## Lógica de la interfaz (`tests/interfaz_grafica.rs`)

- [x] fn la_vista_muestra_las_plantas_de_la_mas_alta_a_la_mas_baja()
- [x] fn la_vista_muestra_la_planta_actual_de_cada_ascensor()
- [x] fn la_vista_muestra_el_destino_y_el_sentido_de_cada_ascensor()
- [x] fn la_vista_describe_el_servicio_de_cada_ascensor_en_espanol()
- [x] fn pulsar_el_boton_de_llamada_de_una_planta_envia_un_ascensor()
- [x] fn la_vista_muestra_las_llamadas_pendientes()
- [x] fn la_botonera_solo_esta_habilitada_en_el_ascensor_que_espera_destino()
- [x] fn pulsar_un_boton_de_la_botonera_lleva_el_ascensor_a_esa_planta()
- [x] fn avanzar_un_paso_mueve_los_ascensores_y_cuenta_los_pasos()
- [x] fn el_avance_automatico_empieza_activo_y_se_puede_pausar_y_reanudar()
- [x] fn un_error_de_una_accion_se_muestra_como_mensaje_legible()
- [x] fn una_accion_correcta_borra_el_mensaje_de_error_anterior()

## Observaciones

- Los 12 tests se escribieron en un solo grupo, con `ejecutar` y `vista` en `todo!()`. Todos fallaron (RED) antes de implementarlos.
- La capa de dibujo con egui (`aplicacion_del_simulador.rs`) y `main.rs` no tienen tests automáticos, como se acordó (R10-R14).
  Se comprobó que la aplicación compila, arranca y se mantiene en marcha 6 segundos sin errores. La ejecución se lanzó desde el
  directorio temporal de trabajo, no desde el repositorio, y creó allí `historico_de_movimientos.txt`.
  La comprobación visual de la ventana queda pendiente para el usuario (`cargo run`).
