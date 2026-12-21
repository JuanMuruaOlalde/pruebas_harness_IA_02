# Refactorización tras programar: botonera y viaje completo de las personas

No cambia el comportamiento. Antes y después: 89 tests en verde y `cargo clippy --all-targets` sin warnings.

## 1. `ServicioDelAscensor` pasa a su propio módulo, `src/dominio/servicio_del_ascensor.rs`

**Qué:** el `enum ServicioDelAscensor` y la constante `PASOS_MAXIMOS_DE_ESPERA_DE_LA_BOTONERA` salen de
`control_de_trafico.rs` a un módulo nuevo. Siguen reexportados desde `dominio`, así que la API pública no cambia.

**Por qué:** el servicio del ascensor es un concepto propio del glosario y funciona como una pequeña máquina
de estados (libre → acudiendo → esperando destino → llevando a la persona → libre). Con su propio módulo,
`control_de_trafico.rs` vuelve a ocuparse solo de coordinar edificio, histórico, reloj y llamadas
(responsabilidad única, SRP). El archivo pasa de unas 380 a 329 líneas.

## 2. Las transiciones de estado pasan a métodos puros de `ServicioDelAscensor`

**Qué:**
- `ServicioDelAscensor::al_asignarle_una_llamada(planta_actual, planta_de_la_llamada)`: sustituye al `if` que había
  en `ControlDeTrafico::atender_llamada` para elegir entre `AcudiendoALaLlamada` y `EsperandoDestino`.
- `ServicioDelAscensor::tras_avanzar_un_paso(planta_actual)`: sustituye al `match` grande de
  `actualizar_el_servicio_de_los_ascensores_tras_el_paso` (llegadas y espera máxima de la botonera).
- `ServicioDelAscensor::planta_de_la_llamada_en_curso(planta_actual)`: sustituye al `match` de
  `la_planta_ya_tiene_una_llamada_pendiente_o_en_curso`.
- Los tres son `pub(super)`: son reglas internas del dominio y no hace falta exponerlas.

**Por qué:**
- Cada regla del viaje está ahora en un solo sitio y con un nombre que dice qué decide.
- Los métodos no dependen ni del edificio ni del histórico ni del reloj: reciben la planta actual y devuelven el
  nuevo servicio. Así son fáciles de leer y, si en el futuro se quiere, de probar por separado.
- Añadir una fase nueva (por ejemplo, paradas intermedias) obliga a revisar esos `match` exhaustivos, y el
  compilador avisa de los que falten.

## 3. Actualización del servicio sin copia intermedia

**Qué:** `actualizar_el_servicio_de_los_ascensores_tras_el_paso` recorre `servicio_por_ascensor` con `iter_mut()`
y actualiza cada servicio en su sitio. Antes copiaba todos los pares a un `Vec` y luego los volvía a insertar.

**Por qué:**
- Es más corto y deja clara la intención: "cada servicio pasa a su estado tras el paso".
- Se puede hacer porque `edificio` y `servicio_por_ascensor` son campos distintos: Rust permite leer uno mientras se modifica el otro.
- Se elimina una asignación innecesaria y la posibilidad de insertar un ascensor por error.

## Revisado y sin cambios

- `pulsar_boton_de_la_botonera`: el orden de las comprobaciones es intencionado. Primero, ascensor existente;
  después, que espere destino; luego, que la planta esté en el edificio; y solo entonces se registra en el histórico.
  Así ningún error deja un movimiento registrado a medias. Se mantiene.
- Tests: las ayudas nuevas (`servicio`, `pulsar_botonera`) están en `tests/comun/mod.rs`, siguiendo el patrón existente.
