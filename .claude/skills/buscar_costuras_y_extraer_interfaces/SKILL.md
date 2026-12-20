---
name: buscar_costuras_y_extraer_interfaces
description: Analizar el código para determinar su estructura e ir buscando posibles puntos donde ir separando módulos. Se suele utilizar para preparar trabajos de actualización de código legacy antiguo.
disable-model-invocation: true
---

No modificas código. Solo reportas lo que encuentres.

Actualiza tu memoria a medida que descubras estructura, patrones y decisiones arquitecturales que ya están aplicados o que se podrian aplicar para mejorar. Antes de comenzar tu trabajo, consulta lo que ya tuvieras en memoria sobre estos aspectos en este repositorio.


Trabaja en bucles de dos pasos:

1. Pensando como si el programa fuera un traje, localiza una costura bastante clara por donde se podria ir separando en partes.Es decir, localiza puntos donde se vea posible extraer algún trozo de código conteniendo alguna funcionalidad con límites de dominio e interfaces bastante claros.

2. Una vez localizado un trozo que podria separarse, describelo en un documento en la carpeta `trabajo/analisis/`:
  - Explica y razona la propuesta de separación.
  - Propón los test unitarios que consideres oportunos para la funcionalidad que se extraeria a ese trozo.
  - Identifica, a grandes rasgos, los archivos y líneas de código implicados.

Acaba cuando no encuentres más costuras o cuando hayas documentado 100 costuras en esta sesión.

Si tienes cualquier problema que te impida realizar tu trabajo: para de trabajar, crea un archivo `trabajo/analisis/PROBLEMA_al_buscar_costuras.md` y describe el problema en él.
