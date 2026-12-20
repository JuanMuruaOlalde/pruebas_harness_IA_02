# Directrices generales de la empresa

- En el sistema gestor de versiones NO se guardan (commit):
  - Archivos mayores de 10 Mbytes.
  - Resultados de compilación tales como archivos binarios ejecutables, binarios intermedios, etc.
  - Archivos generados por el programa durante su ejecución tales como logs, resultados de salida, etc.

- La gestión de fechas y horas interna se ha de hacer siempre en UTC y en formato ISO 8601. Con las correspondientes traslaciones a/desde la zona horaria y los usos del usuario allá donde corresponda. 

- En Rust, toda utilización de `unwrap` o `expect` (salvo en tests) ha de llevar el correspondiente comentario `// PANIC: ...` explicando por qué es correcto.
