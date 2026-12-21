# Refactorización tras programar: interfaz gráfica de usuario para manejar el simulador

No cambia el comportamiento. Antes y después: 111 tests en verde y `cargo clippy --all-targets` sin warnings.

## 1. Consulta directa `SimuladorDeLaInterfaz::avance_automatico_activo()`

**Qué:** el simulador de la interfaz tiene un método nuevo, `avance_automatico_activo()`.
`AplicacionDelSimulador::avanzar_automaticamente_si_toca` lo usa en lugar de `self.simulador.vista().avance_automatico_activo`.
`vista()` también lo usa para rellenar su campo, así que la regla se lee en un solo sitio.

**Por qué:**
- `vista()` construye una foto completa del simulador: varios `Vec`, un `String` de descripción por ascensor y el
  mensaje de error clonado. Construirla solo para leer un booleano hacía ese trabajo dos veces en cada fotograma
  (egui repinta muchas veces por segundo).
- Además, la intención queda más clara: "¿está activo el avance automático?" en lugar de "construye la vista y mira un campo".

## 2. Comentario en la cabecera de la rejilla del edificio

**Qué:** en `dibujar_el_edificio`, un comentario explica qué es cada columna de la cabecera.

**Por qué:** las dos celdas vacías (`ui.label("")`) de la cabecera corresponden a las columnas del botón de llamada
y de la marca de llamada pendiente. Sin el comentario parecían un descuido.

## Revisado y sin cambios

- **Dos capas:** la separación entre la lógica (`simulador_de_la_interfaz.rs`, sin egui y con tests) y el dibujo
  (`aplicacion_del_simulador.rs`) se mantiene. El dibujo solo lee la `VistaDelSimulador` y produce `AccionDelUsuario`.
  Las acciones se aplican después de pintar, para no modificar el estado mientras se dibuja.
- **`filter_map(... .ok())` en `vista()`:** los identificadores salen del propio edificio, así que la vista de cada
  ascensor no puede fallar. Se prefiere esto, con su comentario, antes que un `expect` con `// PANIC:`.
- **`main.rs`:** solo monta las piezas (edificio, histórico, reloj, control, simulador) y abre la ventana. Los errores se
  propagan con `?` como `Box<dyn Error>`, aprovechando los mensajes legibles de la vuelta anterior.
