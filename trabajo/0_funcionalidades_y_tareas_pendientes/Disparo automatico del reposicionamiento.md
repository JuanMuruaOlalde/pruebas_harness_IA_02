# Disparo automático del reposicionamiento

> nota: **A esta funcionalidad le falta pensarla mejor**. Lo recogido aquí hasta ahora son solo ideas preliminares. Borrar esta nota cuando se termine de definir la funcionalidad.

`ControlDeTrafico::reposicionar_ascensores_libres` se ha de ejecutar automáticamente en ciertos momentos del día. Esos momentos serán configurables desde un archivo externo denominado `reposicionar_ascensores_libres_a_plantas_mas_demandadas.config`.

En ese archivo se indicarán franjas horarias en formato hh:mm-hh:mm, una franja en cada linea.

Durante esos intervalos de tiempo, se lanzará el reposicionamiento cada vez que un ascensor esté libre durante más de un minuto.

¿Las franjas se configuran manualmente? , ¿seria conveniente que el propio `control_de_trafico` configurara las más habituales según uso. Me imagino que habrá pautas muy claras, por ejemplo en horarios habituales de entrada o salida según día de la semana ??



