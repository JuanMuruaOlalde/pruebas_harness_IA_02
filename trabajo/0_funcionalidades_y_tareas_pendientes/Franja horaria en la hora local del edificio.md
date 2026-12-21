# Franja horaria en la hora local del edificio

El reposicionamiento de los ascensores libres agrupa las llamadas del histórico por franja horaria
(día de la semana y hora del día). Ahora esa franja se calcula en UTC.

Los hábitos de uso del edificio siguen su hora local. Con el cambio de horario de verano/invierno,
la franja UTC se desplaza una hora respecto a la local, y cerca de medianoche puede cambiar el día de la semana.

Propuesta:
- Configurar la zona horaria del edificio (por ejemplo, `Europe/Madrid`).
- Calcular la franja horaria en la hora local a partir de la marca de tiempo UTC.
- El histórico sigue guardándose en UTC, como indican las directrices.
- Nota: `chrono` necesitaría `chrono-tz` (dependencia nueva, requiere autorización y entrada en el ADR).
