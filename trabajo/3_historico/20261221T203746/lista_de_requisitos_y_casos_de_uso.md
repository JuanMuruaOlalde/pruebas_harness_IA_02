# Requisitos y casos de uso: botonera y viaje completo de las personas

Funcionalidad de origen: `Botonera y viaje completo de las personas.md`.

## Alcance

Completar el viaje de una persona con el `ControlDeTrafico`. La persona llama al ascensor, este acude
a su planta, la persona pulsa en la botonera su planta de destino y el ascensor la lleva hasta allí.
Solo entonces el ascensor vuelve a estar libre.

Fuera de alcance:
- Varias personas en el mismo ascensor y paradas intermedias: un viaje lleva a una sola persona.
- Pulsar la botonera mientras el ascensor ya lleva a alguien.
- El disparo automático del reposicionamiento.

## Cambio de comportamiento respecto a la funcionalidad anterior

Esta funcionalidad **modifica los requisitos R10 y R11 de "Un control de tráfico básico"**:
- Antes (R11): al llegar a la planta de la llamada, el ascensor volvía a estar libre.
  Ahora: se queda esperando a que la persona pulse la botonera.
- Antes (R10): un ascensor libre que ya estaba en la planta de la llamada la atendía y seguía libre.
  Ahora: la atiende sin moverse, deja de estar libre y espera la botonera.

Por eso hay que **modificar 4 tests existentes** (ver `lista_de_tests.md`, sección "Tests existentes que cambian").
Necesita la aprobación explícita del usuario, porque la skill `programar_codigo` no permite modificar tests existentes por su cuenta.

## Requisitos

### Servicio de cada ascensor

- R1. El control lleva, para cada ascensor, su **servicio** (`ServicioDelAscensor`):
  - `Libre`: no atiende a nadie. Puede estar parado o reposicionándose.
  - `AcudiendoALaLlamada { planta_de_la_llamada }`: va a recoger a la persona.
  - `EsperandoDestino { pasos_esperando }`: está en la planta de la llamada, con la persona dentro,
    esperando que pulse la botonera.
  - `LlevandoALaPersona { planta_de_destino }`: lleva a la persona a su destino.
- R2. Se puede consultar el servicio de cada ascensor. Un identificador inexistente da error.
  `ascensor_esta_libre` equivale a que el servicio sea `Libre`.

### Viaje completo

- R3. Una llamada se asigna como hasta ahora: al ascensor libre más cercano o, si no hay ninguno, queda pendiente.
  El ascensor asignado pasa a `AcudiendoALaLlamada`.
- R4. Si el ascensor asignado ya está en la planta de la llamada, pasa directamente a `EsperandoDestino`, sin moverse.
- R5. Al llegar a la planta de la llamada, el ascensor pasa a `EsperandoDestino` con 0 pasos esperando.
- R6. `pulsar_boton_de_la_botonera(ascensor, planta_de_destino)`: la persona elige su destino.
  - Si el ascensor espera destino y la planta es distinta de la actual, registra un movimiento con el
    motivo nuevo `LlevarPersona` y lleva el ascensor a esa planta. Su servicio pasa a `LlevandoALaPersona`.
  - Si la planta es la actual, la persona se baja sin viajar: el ascensor queda `Libre` y no se registra ningún movimiento.
- R7. Al llegar al destino de la persona, el ascensor queda `Libre` y, en ese mismo paso, puede recibir
  una llamada pendiente.
- R8. Si nadie pulsa la botonera en `PASOS_MAXIMOS_DE_ESPERA_DE_LA_BOTONERA` (5) pasos de simulación,
  el ascensor queda `Libre`. Así no se bloquea si la persona se va.
- R9. Una llamada desde una planta donde un ascensor acude o espera destino se ignora: ya está en curso.
  Una llamada desde la planta de destino de un ascensor que lleva a una persona no se ignora.
- R10. Un ascensor que acude, espera o lleva a una persona no está libre: no atiende otras llamadas y no se reposiciona.

### Errores de la botonera

- R11. Pulsar la botonera de un ascensor que no está en `EsperandoDestino` da el error
  `ErrorDelControlDeTrafico::AscensorNoEsperaDestino(ascensor)`. No cambia nada.
- R12. Una planta de destino fuera del edificio da `ErrorDelEdificio::PlantaFueraDelEdificio`
  y un ascensor inexistente, `ErrorDelEdificio::AscensorInexistente`, ambos dentro de `ErrorDelControlDeTrafico`.
  No cambia nada.

### Histórico y reposicionamiento

- R13. `MotivoDeMovimiento` tiene una variante nueva: `LlevarPersona`. `HistoricoEnArchivo` la escribe y la lee como `LlevarPersona`.
- R14. **Qué cuenta como llamada para el reposicionamiento:** solo los movimientos `AtenderLlamada`,
  porque marcan dónde aparece la demanda. Los de `LlevarPersona` (adónde van las personas) y los de
  `Reposicionamiento` no cuentan.
  - Las llamadas atendidas sin moverse también cuentan, como hasta ahora.

## Casos de uso

- CU1. Una persona llama desde la planta 0 a las 08:15. El ascensor 1 está en la 0, así que la atiende sin moverse
  y espera destino. La persona pulsa 5. El ascensor sube a la 5 y queda libre al llegar.
- CU2. Una persona llama desde la 4 y acude el ascensor 1, que está en la 0. Durante el viaje,
  los otros dos ascensores atienden otras llamadas y llega una tercera desde la -2, que queda pendiente.
  El ascensor 1 llega a la 4, la persona pulsa 6 y el ascensor la lleva. Al llegar a la 6 queda libre
  y se le asigna la llamada pendiente de la -2.
- CU3. El ascensor llega a la planta de la llamada y nadie pulsa la botonera. Tras 5 pasos queda libre.

## Notas de diseño

- El servicio reemplaza el mapa `planta_de_la_llamada_en_curso_por_ascensor` de `ControlDeTrafico`.
- Sin dependencias nuevas.
