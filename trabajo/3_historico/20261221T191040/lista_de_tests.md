# Lista de tests

## Edificio

- [x] fn el_edificio_estandar_tiene_plantas_desde_menos_dos_hasta_siete()
- [x] fn el_edificio_estandar_tiene_tres_ascensores_numerados_desde_uno()
- [x] fn crear_edificio_con_planta_mas_baja_por_encima_de_la_mas_alta_devuelve_error()
- [x] fn crear_edificio_sin_la_planta_principal_en_el_rango_devuelve_error()
- [x] fn crear_edificio_sin_ascensores_devuelve_error()
- [x] fn el_edificio_contiene_las_plantas_de_sus_extremos_y_no_las_de_fuera()

## Estado inicial y consultas

- [x] fn al_crear_el_edificio_todos_los_ascensores_estan_en_la_planta_principal()
- [x] fn al_crear_el_edificio_ningun_ascensor_tiene_destino_y_todos_estan_parados()
- [x] fn consultar_un_ascensor_inexistente_devuelve_error()

## Movimiento

- [x] fn indicar_un_destino_no_mueve_el_ascensor_hasta_avanzar_la_simulacion()
- [x] fn indicar_un_destino_por_encima_pone_el_ascensor_subiendo()
- [x] fn indicar_un_destino_por_debajo_pone_el_ascensor_bajando()
- [x] fn avanzar_un_paso_mueve_el_ascensor_una_planta_hacia_su_destino()
- [x] fn el_ascensor_llega_a_su_destino_y_queda_parado_sin_destino()
- [x] fn un_ascensor_parado_no_se_mueve_al_avanzar_la_simulacion()
- [x] fn indicar_como_destino_la_planta_actual_deja_el_ascensor_parado()
- [x] fn indicar_un_nuevo_destino_en_movimiento_sustituye_el_anterior()
- [x] fn mover_un_ascensor_no_afecta_a_los_demas_ascensores()
- [x] fn varios_ascensores_se_mueven_a_la_vez_hacia_destinos_distintos()
- [x] fn un_ascensor_puede_ir_de_la_planta_mas_baja_a_la_mas_alta()

## Errores al mover

- [x] fn mover_un_ascensor_inexistente_devuelve_error()
- [x] fn mover_a_una_planta_por_encima_del_edificio_devuelve_error()
- [x] fn mover_a_una_planta_por_debajo_del_edificio_devuelve_error()
- [x] fn un_destino_fuera_del_edificio_no_modifica_el_estado_del_ascensor()

## Tests adicionales

- [x] fn crear_edificio_con_configuracion_valida_tiene_las_plantas_y_ascensores_indicados()

## Observaciones

- `mover_un_ascensor_inexistente_devuelve_error`: pasó a la primera (sin fase RED). La búsqueda del ascensor por identificador, que devuelve `AscensorInexistente`, ya se había implementado para los tests de movimiento.
- `crear_edificio_con_configuracion_valida_tiene_las_plantas_y_ascensores_indicados`: test adicional que pasó a la primera (sin fase RED). Cubre el camino válido de `Edificio::nuevo`, implementado junto con los tests de errores de configuración.
