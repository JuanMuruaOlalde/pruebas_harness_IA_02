# Requisitos y casos de uso: mensajes legibles para los errores del dominio

Funcionalidad de origen: `Mensajes legibles para los errores del dominio.md`.

## Alcance

Todos los errores públicos del dominio:
- `ErrorDelEdificio` y `MotivoDeConfiguracionInvalida`,
- `ErrorDelHistorico`,
- `ErrorDelControlDeTrafico`,
- `ErrorDeMarcaDeTiempo`.

Todos implementan `std::fmt::Display`, con mensajes en español comprensibles por el usuario, y `std::error::Error`.
La interfaz gráfica, que vendrá en la siguiente funcionalidad, podrá mostrarlos directamente.

No cambia ninguna variante de error ni ningún comportamiento. Sin dependencias nuevas.

## Requisitos

- R1. Cada mensaje empieza en mayúscula, no lleva punto final e incluye los datos que ayudan a entender el error:
  número de ascensor, número de planta, número de línea, contenido, etc.
- R2. Mensajes:

  | Error | Mensaje |
  |---|---|
  | `ErrorDelEdificio::AscensorInexistente(4)` | `El ascensor 4 no existe en el edificio` |
  | `ErrorDelEdificio::PlantaFueraDelEdificio(8)` | `La planta 8 está fuera del edificio` |
  | `ErrorDelEdificio::ConfiguracionInvalida(motivo)` | `La configuración del edificio no es válida: {motivo}` |
  | `MotivoDeConfiguracionInvalida::PlantaMasBajaPorEncimaDeLaMasAlta` | `la planta más baja está por encima de la más alta` |
  | `MotivoDeConfiguracionInvalida::PlantaPrincipalFueraDelRango` | `la planta principal (0) queda fuera del rango de plantas` |
  | `MotivoDeConfiguracionInvalida::SinAscensores` | `el edificio ha de tener al menos un ascensor` |
  | `ErrorDelHistorico::NoSePudoEscribir(detalle)` | `No se pudo escribir en el histórico de movimientos: {detalle}` |
  | `ErrorDelHistorico::NoSePudoLeer(detalle)` | `No se pudo leer el histórico de movimientos: {detalle}` |
  | `ErrorDelHistorico::LineaMalFormada { 3, "abc" }` | `La línea 3 del histórico de movimientos está mal formada: «abc»` |
  | `ErrorDelControlDeTrafico::Edificio(error)` | el mensaje del `ErrorDelEdificio` |
  | `ErrorDelControlDeTrafico::Historico(error)` | el mensaje del `ErrorDelHistorico` |
  | `ErrorDelControlDeTrafico::AscensorNoEsperaDestino(1)` | `El ascensor 1 no está esperando a que se pulse su botonera` |
  | `ErrorDeMarcaDeTiempo::ComponentesInvalidos` | `La fecha y hora indicadas no son válidas` |
  | `ErrorDeMarcaDeTiempo::TextoNoIso8601Utc("hola")` | `«hola» no es una fecha y hora UTC en formato ISO 8601 (AAAA-MM-DDTHH:MM:SSZ)` |

  El motivo de configuración inválida va en minúscula porque se muestra detrás de los dos puntos del error que lo envuelve.
- R3. Los errores que envuelven a otro (`ErrorDelControlDeTrafico::Edificio`/`Historico` y
  `ErrorDelEdificio::ConfiguracionInvalida`) incluyen en su mensaje el del error envuelto.
  Para no repetirlo dos veces al recorrer la cadena de errores, `source()` devuelve `None`.
  Así se siguen las pautas de la API de Rust: el error envuelto va en el mensaje o en `source()`, pero no en los dos.
- R4. Todos implementan `std::error::Error`: se pueden convertir a `Box<dyn std::error::Error>` y propagar con `?`.

## Decisión a tener en cuenta

La propuesta original ponía como ejemplo `La planta 8 está fuera del edificio (plantas de -2 a 7)`.
La variante `PlantaFueraDelEdificio` solo guarda la planta, no el rango del edificio. Incluir el rango
obligaría a cambiar la variante y los tests existentes que la construyen. Se propone dejar el mensaje sin el rango:
`La planta 8 está fuera del edificio`. Si se quiere el rango, puede ser una tarea aparte.

## Casos de uso

- CU1. La interfaz gráfica intenta pulsar la botonera de un ascensor que no espera destino y muestra
  `El ascensor 1 no está esperando a que se pulse su botonera`.
- CU2. Un programa usa `fn main() -> Result<(), Box<dyn std::error::Error>>` y propaga con `?` un error del histórico en archivo.
