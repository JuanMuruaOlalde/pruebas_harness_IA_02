# Requisitos y casos de uso: interfaz gráfica de usuario para manejar el simulador

Funcionalidad de origen: `Interfaz de usuario para manejar el simulador.md`.

## Alcance

Una aplicación de escritorio con `egui` que permite:
- ver la posición de todos los ascensores del edificio,
- pulsar el botón de llamada de una planta,
- pulsar un botón de la botonera de un ascensor para ir a la planta deseada.

Para que los ascensores se muevan, la interfaz también controla el avance de la simulación:
avance automático (un paso por intervalo), que se puede pausar y reanudar, y avance de un paso a mano.

Fuera de alcance:
- botón para reposicionar los ascensores libres (queda como tarea pendiente),
- elegir otro edificio que no sea el estándar,
- ver el histórico desde la interfaz.

## Dependencia nueva (requiere autorización)

- **`eframe`** (https://crates.io/crates/eframe), versión 0.38. Es el marco oficial de `egui` para aplicaciones de
  escritorio: crea la ventana y el bucle de eventos y reexporta `egui` como `eframe::egui`.
  `egui` solo dibuja la interfaz; no sabe abrir una ventana.
- Solo se añade `eframe` a `Cargo.toml`. `egui` llega a través de él, así que no hace falta declararlo aparte.
- **Hay que registrar `eframe` en `documentacion/architecture_decision_record.md` antes de implementar.**
  Lo tiene que hacer el usuario: no se puede modificar ese archivo.

## Arquitectura (hexagonal)

La interfaz es un adaptador de entrada, en `src/adaptadores/interfaz_grafica/`, con dos capas:

1. **Lógica de la interfaz, sin egui y con tests:**
   - `SimuladorDeLaInterfaz<H, R>`: envuelve el `ControlDeTrafico` y guarda:
     - el número de pasos simulados,
     - si el avance automático está activo,
     - el último mensaje de error.
   - `AccionDelUsuario`: `PulsarBotonDeLlamada(planta)`, `PulsarBotonDeLaBotonera(ascensor, planta)`,
     `AvanzarUnPaso` y `PausarOReanudarElAvanceAutomatico`.
   - `SimuladorDeLaInterfaz::ejecutar(accion)` y `SimuladorDeLaInterfaz::vista() -> VistaDelSimulador`:
     una foto, de solo lectura, de todo lo que hay que dibujar.
2. **Dibujo con egui (`AplicacionDelSimulador`, implementa `eframe::App`):**
   - Pinta la `VistaDelSimulador` y convierte los clics en `AccionDelUsuario`.
   - No tiene lógica propia, así que no tiene tests automáticos: se comprueba a mano con `cargo run`.

`src/main.rs`:
- Monta un `Edificio::estandar()`, un `HistoricoEnArchivo`, un `RelojDelSistema` y el `ControlDeTrafico`, y abre la ventana.
- Devuelve `Result<(), Box<dyn std::error::Error>>` y aprovecha los mensajes legibles de la vuelta anterior.

## Requisitos

### Vista (`VistaDelSimulador`)

- R1. Lista las plantas del edificio de la más alta a la más baja, como se ven en un edificio.
- R2. Para cada ascensor (`VistaDeUnAscensor`) muestra:
  - su identificador, planta actual, planta de destino (si tiene) y sentido de movimiento,
  - su servicio y un texto en español que lo describe:
    - `Libre`,
    - `Acudiendo a la planta 3`,
    - `Esperando que se pulse la botonera`,
    - `Llevando a una persona a la planta 5`,
  - si su botonera está habilitada, que solo ocurre cuando espera destino.
- R3. Muestra las plantas con llamada pendiente, por orden de llegada.
- R4. Muestra el número de pasos simulados, si el avance automático está activo y el último mensaje de error (si hay).

### Acciones del usuario

- R5. `PulsarBotonDeLlamada(planta)` llama a `ControlDeTrafico::llamar_desde_la_planta`.
- R6. `PulsarBotonDeLaBotonera(ascensor, planta)` llama a `ControlDeTrafico::pulsar_boton_de_la_botonera`.
- R7. `AvanzarUnPaso` llama a `ControlDeTrafico::avanzar_un_paso` y suma 1 a los pasos simulados.
- R8. `PausarOReanudarElAvanceAutomatico` alterna el avance automático. Al empezar está activo.
- R9. Si una acción falla, la vista muestra el mensaje legible del error (su `Display`) y la aplicación no se cierra.
  Una acción posterior que va bien borra el mensaje.

### Ventana (egui, comprobación manual)

- R10. Título de la ventana: `Simulador de ascensores`.
- R11. Edificio dibujado como una rejilla:
  - Hay una fila por planta, de la más alta a la más baja.
  - En la primera columna, el número de la planta, su botón de llamada y una marca si tiene una llamada pendiente.
  - Hay una columna por ascensor. La celda de la planta actual del ascensor muestra el ascensor con su sentido (▲, ▼ o ■).
- R12. Para cada ascensor, un panel muestra su texto de servicio y su botonera (un botón por planta). La botonera
  está deshabilitada salvo cuando espera destino.
- R13. Una barra de control tiene:
  - los botones `Pausar`/`Reanudar` y `Avanzar un paso`,
  - los pasos simulados,
  - el último mensaje de error, en rojo.
- R14. Con el avance automático activo, se ejecuta un paso cada 1 segundo. La ventana pide repintarse para que el avance siga aunque no se mueva el ratón.

### Histórico de la aplicación

- R15. La aplicación guarda el histórico en `historico_de_movimientos.txt`, en el directorio desde el que se ejecuta.
  Ese archivo lo genera el programa, así que se añade a `.gitignore`, como piden las directrices.
- R16. Si el histórico no se puede abrir, `main` termina mostrando el mensaje legible del error.

## Casos de uso

- CU1. El usuario abre la aplicación: ve las 10 plantas y los 3 ascensores en la planta 0, libres, y el avance automático en marcha.
- CU2. Pulsa `Llamar` en la planta 5: el ascensor 1 empieza a subir. Al llegar, su botonera se habilita.
  El usuario pulsa `-2` y el ascensor baja hasta la -2. Al llegar, vuelve a estar libre.
- CU3. Pausa la simulación y avanza paso a paso con `Avanzar un paso`.

## Notas

- Este entorno de trabajo puede no tener pantalla. La comprobación manual de la ventana (R10-R14) puede quedar
  pendiente para el usuario. Los tests automáticos cubren R1-R9.
