# Disparo automático del reposicionamiento

`ControlDeTrafico::reposicionar_ascensores_libres` solo se ejecuta cuando se le llama explícitamente.

Hay que decidir cuándo se lanza automáticamente. Por ejemplo:
- cuando un ascensor queda libre tras atender una llamada,
- al empezar cada franja horaria,
- cada cierto número de pasos de simulación.

Hay que evitar que los ascensores oscilen entre plantas por reposicionamientos demasiado frecuentes.
