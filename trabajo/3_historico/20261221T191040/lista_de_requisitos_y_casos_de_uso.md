# Requisitos y casos de uso: estructura básica del edificio y ascensores

Funcionalidad de origen: `Estructura basica del edificio y ascensores.md`.

## Alcance

Implementar el modelo de dominio de la simulación (sin interfaz gráfica ni control de tráfico):
un edificio con sus plantas y sus ascensores, la consulta de la posición de cada ascensor
y el movimiento independiente de cada ascensor hacia la planta que se le indique.

## Requisitos

### Edificio

- R1. El edificio tiene 7 plantas por encima de la planta principal y 2 por debajo:
  identificadores de planta de -2 a 7, ambos incluidos (10 plantas en total).
- R2. El edificio tiene 3 ascensores, con identificadores de ascensor 1, 2 y 3.
- R3. Todos los ascensores pueden ir a todas las plantas del edificio.
- R4. Ha de existir una forma de crear el edificio estándar descrito (R1, R2) y,
  para poder probar y ampliar en el futuro, una forma de crear un edificio indicando
  la planta más baja, la planta más alta y el número de ascensores.
  - La planta más baja no puede estar por encima de la más alta.
  - La planta principal (0) ha de estar dentro del rango de plantas.
  - Ha de haber al menos un ascensor.
  - Si no se cumple alguna de estas condiciones, la creación devuelve un error (no hace `panic`).

### Ascensor

- R5. Cada ascensor tiene una planta actual (su posición) y, opcionalmente, una planta de destino.
- R6. Al crear el edificio, todos los ascensores están en la planta principal (0) y sin destino (parados).
- R7. Se puede consultar en cualquier momento la planta actual de cualquier ascensor por su identificador.
- R8. Se puede consultar la planta de destino de un ascensor (si la tiene).

### Movimiento

- R9. Se puede indicar a un ascensor concreto una planta de destino. Hacerlo no afecta a los demás ascensores.
- R10. Indicar un destino no mueve el ascensor instantáneamente: el movimiento ocurre al avanzar la simulación.
- R11. Cada paso de simulación (`avanzar_un_paso`) mueve cada ascensor que tenga destino
  una planta hacia ese destino. Todos los ascensores se mueven a la vez e independientemente.
- R12. Cuando un ascensor llega a su planta de destino, queda parado en ella y sin destino.
- R13. Un ascensor sin destino no se mueve al avanzar la simulación.
- R14. Indicar como destino la planta en la que ya está el ascensor lo deja parado, sin destino.
- R15. Indicar un nuevo destino a un ascensor que ya está en movimiento sustituye el destino anterior.
- R16. Se puede consultar el sentido de movimiento de un ascensor: subiendo, bajando o parado.

### Errores

- R17. Consultar o mover un ascensor con un identificador inexistente devuelve un error (no `panic`).
- R18. Indicar como destino una planta fuera del rango del edificio devuelve un error y no
  modifica el estado del ascensor.

## Casos de uso

- CU1. Crear el edificio estándar y consultar que los 3 ascensores están en la planta 0.
- CU2. Ordenar al ascensor 1 ir a la planta 5; avanzar la simulación 5 pasos; el ascensor 1 está en la 5
  y parado, los ascensores 2 y 3 siguen en la 0.
- CU3. Ordenar al ascensor 2 ir a la planta -2 y al 3 ir a la 7; avanzar pasos; cada uno se desplaza
  hacia su destino sin interferir con los otros; en un momento intermedio se consulta la posición de cada uno.
- CU4. Intentar mover el ascensor 4 o consultar el ascensor 0: se obtiene error de ascensor inexistente.
- CU5. Intentar mover un ascensor a la planta 8 o a la -3: se obtiene error de planta fuera del edificio.

## Notas de diseño

- Dominio puro, sin dependencias externas. No hace falta ninguna dependencia nueva en `Cargo.toml`.
- Usar tipos de dominio (newtypes) para `IdentificadorDePlanta` e `IdentificadorDeAscensor`
  en lugar de enteros sueltos.
- Los errores se modelan con un `enum` de dominio (por ejemplo `ErrorDelEdificio`) con variantes
  `AscensorInexistente`, `PlantaFueraDelEdificio` y `ConfiguracionInvalida`.
- Ubicar el código en un módulo de dominio (por ejemplo `src/dominio/`), separado de `main.rs`,
  como base de la arquitectura hexagonal. `main.rs` puede quedarse como está o hacer una
  pequeña demostración; no es objetivo de esta funcionalidad.
- El tiempo de simulación se modela como pasos discretos; no se usa el reloj del sistema.
