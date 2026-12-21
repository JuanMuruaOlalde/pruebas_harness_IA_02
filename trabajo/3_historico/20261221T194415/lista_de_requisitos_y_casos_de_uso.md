# Requisitos y casos de uso: un control de tráfico básico

Funcionalidad de origen: `Un control de trafico basico.md`.

## Alcance

Un servicio de dominio `ControlDeTrafico` que gobierna el `Edificio` ya existente. Tiene tres partes:

- **A. Envío:** enviar el ascensor libre más cercano a la planta donde se pulsa un botón de llamada.
- **B. Histórico:** conservar un histórico permanente de movimientos, etiquetados con día y hora (UTC, ISO 8601).
- **C. Reposicionamiento:** con el histórico del último mes, mover los ascensores libres a las plantas
  donde es más probable que haya llamadas, según el día de la semana y la hora.

Fuera de alcance:
- la botonera (el destino que elige la persona una vez dentro del ascensor),
- la interfaz de usuario,
- la zona horaria del edificio,
- cuándo se dispara automáticamente el reposicionamiento.

## Arquitectura (hexagonal)

- **Dominio** (`src/dominio/`):
  - `MarcaDeTiempoUtc` y `DiaDeLaSemana`: tipos de valor.
  - `Movimiento` y `MotivoDeMovimiento`: entradas del histórico.
  - `ControlDeTrafico`: servicio de dominio.
  - Puertos (traits): `Reloj` y `HistoricoDeMovimientos`.
- **Adaptadores** (`src/adaptadores/`):
  - `RelojDelSistema`: usa `std::time::SystemTime`.
  - `RelojManual`: lo fija y avanza quien lo usa; sirve para tests y simulación.
  - `HistoricoEnMemoria`: no persistente; para tests.
  - `HistoricoEnArchivo`: el histórico permanente, en un archivo de texto.
- **Dependencia nueva: `chrono`**, autorizada en `documentacion/architecture_decision_record.md` (2026-12-21).
  - En `Cargo.toml`: `chrono = { version = "0.4", default-features = false, features = ["std", "clock"] }`.
    La característica `clock` hace falta para `Utc::now()` en `RelojDelSistema`.
  - `MarcaDeTiempoUtc` es un tipo de valor del dominio que envuelve `chrono::DateTime<Utc>`.
    Así el resto del código no depende directamente de `chrono`, y el día de la semana se expresa
    con el tipo de dominio `DiaDeLaSemana`.
  - El archivo del histórico es de texto plano, sin `serde`.

## Requisitos

### Marca de tiempo (UTC, ISO 8601)

- R1. `MarcaDeTiempoUtc` representa un instante en UTC con precisión de segundos.
- R2. Se crea desde sus componentes (año, mes, día, hora, minuto, segundo). Con componentes inválidos
  devuelve error, por ejemplo: mes 13, 30 de febrero, hora 24, minuto 60. La validación del calendario la hace `chrono`.
- R3. Se escribe y se lee en formato ISO 8601 UTC `AAAA-MM-DDTHH:MM:SSZ`, por ejemplo `2026-12-21T19:11:26Z`.
  Un texto en otro formato devuelve error.
- R4. Da su día de la semana (lunes a domingo) y su hora del día (0 a 23).
- R5. Se le pueden restar días. Las marcas de tiempo se comparan y se ordenan cronológicamente.

### Reloj (puerto)

- R6. El control obtiene la hora actual a través del puerto `Reloj` y nunca consulta directamente el reloj del sistema.

### A. Envío del ascensor libre más cercano

- R7. Una persona pulsa el botón de llamada de una planta y el control registra una llamada desde esa planta.
- R8. **Ascensor libre**: el que no está atendiendo ninguna llamada. Un ascensor que se está reposicionando está libre.
- R9. La llamada se asigna al ascensor libre más cercano, el de menor distancia entre su planta actual y la de la llamada.
  Si hay empate, se elige el de menor identificador. El ascensor asignado recibe como destino la planta de la llamada
  y deja de estar libre.
- R10. Si un ascensor libre ya está en la planta de la llamada, la atiende sin moverse y sigue libre.
- R11. Al llegar a la planta de la llamada, el ascensor deja de atenderla y vuelve a estar libre.
- R12. Si no hay ningún ascensor libre, la llamada queda pendiente. Las llamadas pendientes se asignan
  por orden de llegada a medida que quedan ascensores libres, al avanzar la simulación.
- R13. Una llamada desde una planta que ya tiene una llamada pendiente o en curso se ignora, sin error.
- R14. Una llamada desde una planta fuera del edificio devuelve error.
- R15. El control avanza la simulación con su propio `avanzar_un_paso`. En cada paso:
  - avanza el edificio,
  - libera los ascensores que han llegado,
  - asigna las llamadas pendientes que se pueda.
- R16. Se puede consultar el estado: el edificio (de solo lectura), las llamadas pendientes y si un ascensor está libre.

### B. Histórico de movimientos

- R17. Cada vez que se envía un ascensor se registra un `Movimiento` con:
  - la marca de tiempo del reloj,
  - el identificador del ascensor,
  - la planta de origen y la de destino,
  - el motivo: `AtenderLlamada` o `Reposicionamiento`.
- R18. Atender una llamada sin moverse también registra un movimiento, con el origen igual al destino.
  Así el histórico conserva todas las llamadas atendidas, incluidas las de la planta principal.
- R19. Una llamada pendiente registra su movimiento cuando se le asigna ascensor, con la marca de tiempo de ese momento.
- R20. El puerto `HistoricoDeMovimientos` permite:
  - registrar un movimiento,
  - obtener los movimientos entre dos marcas de tiempo, ambas incluidas, ordenados cronológicamente.
  - Los errores del histórico se devuelven como `ErrorDelHistorico` y el control los propaga.
- R21. `HistoricoEnArchivo` es permanente:
  - Añade cada movimiento al final del archivo, una línea legible por movimiento,
    con el formato `AAAA-MM-DDTHH:MM:SSZ;ascensor;origen;destino;motivo`.
  - Crea el archivo si no existe.
  - Al volver a abrir el mismo archivo, conserva los movimientos anteriores.
  - Una línea mal formada da error al leer.

### C. Reposicionamiento de los ascensores libres

- R22. `reposicionar_ascensores_libres` toma la marca de tiempo actual y la franja horaria correspondiente
  (día de la semana y hora del día).
- R23. Del histórico, toma los movimientos del último mes (los últimos 30 días hasta ahora), con motivo
  `AtenderLlamada` y en la misma franja horaria (mismo día de la semana y misma hora).
- R24. Cuenta las llamadas por planta (la planta de destino de cada movimiento) y ordena las plantas
  de más a menos llamadas. Si hay empate, va antes la más cercana a la planta principal y, después, la más baja.
- R25. Asigna tantas plantas objetivo como ascensores libres haya y las recorre en ese orden.
  - A cada planta objetivo le asigna el ascensor libre aún sin asignar más cercano.
  - Si hay empate, elige el de menor identificador.
  - Si el ascensor ya está en esa planta, no se mueve.
- R26. Cada ascensor reposicionado registra un movimiento con motivo `Reposicionamiento`.
  Los reposicionamientos no cuentan como llamadas en reposicionamientos posteriores.
- R27. Si en la franja no hay ninguna llamada en el histórico, no se mueve ningún ascensor.
- R28. Los ascensores que están atendiendo una llamada no se reposicionan.

## Casos de uso

- CU1. Edificio estándar, todos los ascensores en la 0. El ascensor 3 está en la 5 y los demás en la 0.
  Una persona llama desde la 4: va el ascensor 3.
- CU2. Los 3 ascensores van ocupados atendiendo llamadas y llega otra desde la 2: queda pendiente.
  Cuando se libera un ascensor, se le asigna.
- CU3. El reloj marca un lunes a las 08:xx. En el último mes hubo, los lunes de 08:00 a 08:59, muchas llamadas
  desde la 0 y unas cuantas desde la 5. Con los 3 ascensores libres, al reposicionar uno queda (o va) a la 0 y otro va a la 5.
- CU4. Se cierra el programa y se vuelve a abrir el `HistoricoEnArchivo`: los movimientos anteriores siguen ahí.

## Notas

- Simplificación: la franja horaria se calcula en UTC. En un edificio real convendría usar su hora local;
  queda como tarea pendiente.
- Tests del archivo: usan un archivo de nombre único en `std::env::temp_dir()` y lo borran al terminar;
  nada se escribe dentro del repositorio.
- No se usa `unwrap`/`expect` fuera de los tests sin su comentario `// PANIC: ...`.
