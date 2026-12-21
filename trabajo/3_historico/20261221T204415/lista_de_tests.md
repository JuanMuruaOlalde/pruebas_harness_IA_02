# Lista de tests

## Marca de tiempo UTC (`tests/marca_de_tiempo_utc.rs`)

- [x] fn una_marca_de_tiempo_creada_desde_componentes_devuelve_esos_componentes()
- [x] fn crear_una_marca_de_tiempo_con_componentes_invalidos_devuelve_error()
- [x] fn la_marca_de_tiempo_se_escribe_en_formato_iso_8601_utc()
- [x] fn la_marca_de_tiempo_se_lee_desde_texto_iso_8601_utc()
- [x] fn leer_un_texto_que_no_es_iso_8601_utc_devuelve_error()
- [x] fn el_dia_de_la_semana_se_calcula_correctamente()
- [x] fn la_hora_del_dia_se_obtiene_de_la_marca_de_tiempo()
- [x] fn restar_dias_a_una_marca_de_tiempo_cruza_meses_y_anios()
- [x] fn las_marcas_de_tiempo_se_ordenan_cronologicamente()

## Relojes (`tests/relojes.rs`)

- [x] fn el_reloj_manual_devuelve_la_marca_de_tiempo_fijada()
- [x] fn el_reloj_manual_avanza_los_segundos_indicados()
- [x] fn el_reloj_del_sistema_devuelve_una_marca_de_tiempo_actual()

## A. Envío del ascensor libre más cercano (`tests/control_de_trafico_envio.rs`)

- [x] fn al_crear_el_control_todos_los_ascensores_estan_libres_y_no_hay_llamadas_pendientes()
- [x] fn una_llamada_envia_el_ascensor_libre_mas_cercano()
- [x] fn con_empate_de_distancia_se_envia_el_ascensor_de_menor_identificador()
- [x] fn un_ascensor_que_atiende_una_llamada_no_esta_libre()
- [x] fn una_llamada_desde_la_planta_de_un_ascensor_libre_se_atiende_sin_moverlo()
- [x] fn el_ascensor_vuelve_a_estar_libre_al_llegar_a_la_planta_de_la_llamada()
- [x] fn una_llamada_sin_ascensores_libres_queda_pendiente()
- [x] fn las_llamadas_pendientes_se_atienden_por_orden_de_llegada_al_quedar_libres_ascensores()
- [x] fn una_llamada_desde_una_planta_con_llamada_en_curso_se_ignora()
- [x] fn una_llamada_desde_una_planta_con_llamada_pendiente_se_ignora()
- [x] fn una_llamada_desde_una_planta_fuera_del_edificio_devuelve_error()
- [x] fn un_ascensor_que_se_esta_reposicionando_esta_libre_y_atiende_llamadas()

## B. Histórico de movimientos (`tests/control_de_trafico_historico.rs`, `tests/historico_en_archivo.rs`)

- [x] fn enviar_un_ascensor_a_una_llamada_registra_un_movimiento_completo()
- [x] fn atender_una_llamada_sin_moverse_registra_un_movimiento_con_origen_igual_al_destino()
- [x] fn una_llamada_pendiente_registra_su_movimiento_con_la_marca_de_tiempo_de_su_asignacion()
- [x] fn una_llamada_ignorada_no_registra_ningun_movimiento()
- [x] fn el_historico_en_memoria_devuelve_los_movimientos_entre_dos_marcas_de_tiempo_incluidas()
- [x] fn el_historico_en_memoria_devuelve_los_movimientos_ordenados_cronologicamente()
- [x] fn el_historico_en_archivo_crea_el_archivo_si_no_existe()
- [x] fn el_historico_en_archivo_guarda_cada_movimiento_en_una_linea_legible()
- [x] fn el_historico_en_archivo_conserva_los_movimientos_al_volver_a_abrirlo()
- [x] fn el_historico_en_archivo_devuelve_los_movimientos_entre_dos_marcas_de_tiempo_incluidas()
- [x] fn el_historico_en_archivo_con_una_linea_mal_formada_devuelve_error_al_leer()

## C. Reposicionamiento (`tests/control_de_trafico_reposicionamiento.rs`)

- [x] fn sin_llamadas_en_el_historico_el_reposicionamiento_no_mueve_ningun_ascensor()
- [x] fn el_reposicionamiento_envia_un_ascensor_libre_a_la_planta_con_mas_llamadas_en_la_franja()
- [x] fn el_reposicionamiento_reparte_los_ascensores_libres_entre_las_plantas_con_mas_llamadas()
- [x] fn con_empate_de_llamadas_se_prioriza_la_planta_mas_cercana_a_la_principal()
- [x] fn el_reposicionamiento_solo_tiene_en_cuenta_el_ultimo_mes()
- [x] fn el_reposicionamiento_solo_tiene_en_cuenta_el_mismo_dia_de_la_semana()
- [x] fn el_reposicionamiento_solo_tiene_en_cuenta_la_misma_hora_del_dia()
- [x] fn el_reposicionamiento_no_cuenta_los_movimientos_de_reposicionamiento()
- [x] fn el_reposicionamiento_no_mueve_los_ascensores_que_atienden_llamadas()
- [x] fn un_ascensor_libre_que_ya_esta_en_una_planta_objetivo_no_se_mueve()
- [x] fn el_reposicionamiento_registra_sus_movimientos_en_el_historico()

## Observaciones

- Todos los tests pasaron por la fase RED antes de implementarlos.
- Los tests no siempre quedaron en los archivos previstos:
  - Los dos tests del histórico en memoria están en `tests/historico_en_memoria.rs`.
  - `un_ascensor_que_se_esta_reposicionando_esta_libre_y_atiende_llamadas` se implementó con el grupo C,
    porque necesita el reposicionamiento, y está en `tests/control_de_trafico_reposicionamiento.rs`.
- Las ayudas compartidas por los tests del control y del archivo están en `tests/comun/mod.rs`.
