# Glosario de dominio

Nomenclatura a emplear. Se irá ampliando a medida que surjan nuevos conceptos/términos.

## De uso general

- **edificio**.
- **ascensor**.
- **planta**. 
- **identificador de ascensor**: número que distingue a cada ascensor del edificio. Se numeran desde 1.
- **identificador de planta**: número que distingue a cada planta del edificio; 0 es la planta principal por donde habitualmente se accede al edificio; números positivos por encima de ella y números negativos por debajo de ella.
- **persona**: alguien que utiliza un ascensor para desplazarse.
- **planta principal**: la planta 0.
- **planta más baja** / **planta más alta**: los extremos del rango de plantas del edificio. En el edificio estándar, la -2 y la 7.
- **edificio estándar**: el edificio de la simulación: plantas de la -2 a la 7 y 3 ascensores.

## Para la simulación

- **planta actual** (de un ascensor): la planta en la que está el ascensor en este momento; su posición.
- **planta de destino** (de un ascensor): la planta a la que se le ha indicado que vaya. Un ascensor puede no tener destino.
- **sentido de movimiento**: subiendo, bajando o parado.
- **ascensor parado**: el que no tiene planta de destino.
- **paso de simulación**: unidad discreta de tiempo de la simulación; en cada paso, cada ascensor con destino avanza una planta hacia él.

## Para el control de ascensores

- **distancia** (entre dos plantas): número de plantas que las separan, el valor absoluto de la diferencia entre sus identificadores.
- **botón de llamada**: botón situado en una planta con el que una persona pide un ascensor; un botón por planta.
- **llamada**: pulsación de un botón de llamada. **llamada pendiente**: la que espera a que quede libre algún ascensor para atenderla.
- **botonera**: botones de dentro de un ascensor, un botón por planta, para elegir la planta de destino.
- **control de tráfico**: servicio que decide qué ascensor atiende cada llamada y dónde esperan los ascensores libres.
- **ascensor libre**: el que no está atendiendo a ninguna persona: ni acude a una llamada, ni espera destino, ni lleva a nadie. Un ascensor que se está reposicionando está libre.
- **atender una llamada**: enviar un ascensor a la planta de la llamada. La llamada queda **en curso** mientras el ascensor acude a esa planta o espera allí destino.
- **viaje** (de una persona): desde que su llamada se asigna a un ascensor hasta que este la deja en su planta de destino.
- **servicio del ascensor**: en qué fase de un viaje está el ascensor. Puede ser *libre*, *acudiendo a la llamada*, *esperando destino* o *llevando a la persona*.
- **esperando destino**: el ascensor está en la planta de la llamada con la persona dentro, a la espera de que pulse la botonera.
- **espera máxima de la botonera**: pasos de simulación que un ascensor espera destino antes de volver a estar libre si nadie pulsa la botonera.
- **llevar a la persona**: trasladar a la persona desde la planta de la llamada hasta la planta que eligió en la botonera.
- **ascensor más cercano** (a una planta): el de menor distancia entre su planta actual y esa planta. Si hay empate, el de menor identificador.
- **movimiento**: envío de un ascensor desde una planta de origen a una planta de destino, con su marca de tiempo y su motivo.
- **motivo de movimiento**: *atender llamada*, *llevar persona* o *reposicionamiento*.
- **histórico de movimientos**: registro permanente de todos los movimientos.
- **reposicionamiento**: mover los ascensores libres a las plantas donde es más probable que haya llamadas, para que las futuras se atiendan antes.
- **franja horaria**: combinación de día de la semana y hora del día (por ejemplo, lunes de 08:00 a 08:59). Se usa para agrupar las llamadas del histórico.
- **último mes**: los últimos 30 días hasta el momento actual.

## Interfaz de usuario

- **avance automático**: modo en el que la interfaz ejecuta un paso de simulación a intervalos regulares. Se puede pausar y reanudar.
- **pasos simulados**: número de pasos de simulación ejecutados desde que se abrió la aplicación.
- **vista del simulador**: foto, de solo lectura, del estado del simulador que la interfaz dibuja.

## Tiempo

- **marca de tiempo**: instante en UTC, con precisión de segundos. Se escribe en formato ISO 8601: `AAAA-MM-DDTHH:MM:SSZ`.
- **reloj**: lo que da la marca de tiempo actual. Puede ser el del sistema o uno manual (para tests y simulación).
