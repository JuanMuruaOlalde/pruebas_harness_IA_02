# Reposicionar ascensores desde la interfaz

La interfaz gráfica permite llamar al ascensor, pulsar la botonera y avanzar la simulación, pero no lanzar
`ControlDeTrafico::reposicionar_ascensores_libres`.

Propuesta:
- Añadir la acción `AccionDelUsuario::ReposicionarAscensoresLibres` y un botón `Reposicionar ascensores libres` en la barra de control.
- Más adelante, cuando se defina el disparo automático del reposicionamiento
  (ver `Disparo automatico del reposicionamiento.md`), mostrar en la interfaz cuándo se ha lanzado.
