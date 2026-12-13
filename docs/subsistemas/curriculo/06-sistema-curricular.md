# 06 — Sistema curricular

<!-- estado:inicio -->
> **Estado de implementación** — revisado el 2026-12-11.
>
> Niveles 0–13 implementados (Fases 7, 12 y 13).
>
> | Sección o regla | Estado | Nota |
> |-----------------|--------|------|
> | Matriz de avance, niveles 0–5 | ✅ | Ver el interno del currículo |
> | Explicación humana | ✅ | `aonix::explain` explica cualquier circuito |
> | Estabilidad, diversidad, repaso de niveles | ⬜ | Criterios complementarios |
> | Política de retroceso | 🟡 | Un nivel abierto no se cierra; no hay avisos |
>
> ✅ implementado · 🟡 parcial · ❌ el código lo incumple · ⬜ sin implementar · ⏸ en pausa · ⚠️ texto desactualizado
>
> Ver también: [hallazgos](../../revision/2026-12/02-hallazgos.md).
<!-- estado:fin -->

## Filosofía

AONIX es un mundo formal **organizado como videojuego**. El aprendizaje progresa por niveles, cada uno con metas claras, pruebas proporcionales y criterios de avance objetivos.

**Regla central:** el avance se gana por **demostración de dominio**, nunca por tiempo, nunca por intervención manual no auditable.

## Anatomía de un nivel

Cada nivel define:

- **Tipos de entradas** permitidas.
- **Tipos de salidas** permitidas.
- **Metas** (clases de tarea que se proponen).
- **Dificultad** (composición de N tareas con N₁ exhaustivas, N₂ aleatorias, etc.).
- **Pruebas requeridas** (qué suites debe superar un circuito para ser aceptado).
- **Criterios de avance** (qué tasa de éxito, qué estabilidad).
- **Métricas mínimas** (umbrales de evaluador: máximo de compuertas tolerable, profundidad razonable).
- **Tareas desbloqueables** al superar el nivel.
- **Condiciones de éxito** del nivel completo.
- **Condiciones de fallo** del nivel (cuándo el agente debe quedarse, no avanzar).

## Anatomía de una tarea

Una tarea es la unidad operativa. Toda tarea tiene:

- `name` — identificador legible.
- `level` — nivel curricular al que pertenece.
- `inputs` — número y etiquetas.
- `outputs` — número y etiquetas.
- `semantic_tags` — opcionales.
- `expected_behavior` — spec formal (tabla de verdad, propiedad, modelo).
- `required_tests` — referencias a suites en memoria de pruebas.
- `success_criteria` — qué exige superar.
- `evaluated_metrics` — qué mide el evaluador (con pesos).
- `initial_state` — circuito parcial inicial (usualmente vacío).
- `allowed_actions` — subconjunto de acciones permitidas en este nivel.

**Restricción absoluta:** una tarea **nunca le dice al sistema qué compuerta derivada usar**. La tarea declara la meta; descubrir la estructura es trabajo del agente.

### Ejemplo correcto

```
Tarea: comportamiento de acarreo de un bit

Entradas:
  first_input_bit
  second_input_bit
Salida:
  carry_output   (semantic_tag: carry)
Meta:
  La salida debe activarse solo cuando ambas entradas estén activas.
Primitivas disponibles:
  AND, OR, NOT
```

La tarea **no dice** "usa AND". Solo define la meta. El agente descubre que `carry_output = first_input_bit AND second_input_bit`.

## Progresión de niveles

### Nivel 0 — Mundo formal

**Propósito:** representar el mundo. No se construyen circuitos completos todavía; se aprende el vocabulario.

**Conceptos introducidos:**
- Señales (entradas, salidas, intermedias).
- Compuertas primitivas AND, OR, NOT.
- Concepto de circuito como grafo 2D.
- Concepto de tarea, estado, prueba.

**Tareas tipo:** identificar componentes, leer un `.aoncir` mínimo, simular una entrada, leer una tabla de verdad pequeña.

**Pruebas:** comprensión correcta del modelo.

### Nivel 1 — Lógica de una entrada

**Propósito:** construir comportamientos triviales con una entrada.

**Tareas tipo:**
- `Y = A` (puente trivial — no requiere compuerta).
- `Y = NOT A`.
- `Y = constante 0`.
- `Y = constante 1`.

**Pruebas:** exhaustiva (2 combinaciones).

### Nivel 2 — Lógica de dos entradas

**Propósito:** resolver las funciones booleanas de dos entradas como tareas. **Sin convertir derivadas en primitivas.**

**Tareas tipo:**
- `Y = A AND B`.
- `Y = A OR B`.
- `Y = NOT (A AND B)` (NAND como comportamiento).
- `Y = NOT (A OR B)` (NOR como comportamiento).
- `Y = (A AND NOT B) OR (NOT A AND B)` (XOR como comportamiento).
- `Y = NOT ((A AND NOT B) OR (NOT A AND B))` (XNOR como comportamiento).

Las 16 funciones booleanas de dos entradas son tarea. Las "compuertas derivadas" aparecen como **comportamiento descubierto**, nunca como primitivas. Esta distinción es la lección central del nivel 2.

**Pruebas:** exhaustiva (4 combinaciones) + casos límite (todo-cero, todo-uno).

### Nivel 3 — Lógica de tres o más entradas

**Propósito:** combinatoria amplia y comienzo de pruebas más serias.

**Tareas tipo:**
- Mayoría de tres (`Y = (A AND B) OR (A AND C) OR (B AND C)`).
- Paridad de tres (XOR de tres como comportamiento).
- Detección de patrón específico en 3-4 bits.

**Pruebas:** exhaustiva mientras sea viable (8 a 16 combinaciones); empieza a aparecer reutilización de subexpresiones.

### Nivel 4 — Multi-salida

**Propósito:** circuitos con varias salidas que pueden compartir señales internas. Aparece reutilización deliberada.

**Tareas tipo:**
- Half adder (`sum`, `carry`) — ambas salidas comparten subexpresiones.
- Comparador de 1 bit (`A=B`, `A>B`, `A<B`).
- Decodificador 2-a-4.

**Pruebas:** exhaustiva + verificación por señal semántica (`sum` se comprueba contra spec de suma; `carry` contra spec de acarreo).

### Nivel 5 — Circuitos nombrados simples

**Propósito:** construir entidades con identidad. El circuito gana nombre canónico y se vuelve guardable como `.aoncir`.

**Tareas tipo:**
- Multiplexor 2-a-1.
- Multiplexor 4-a-1.
- Demultiplexor 1-a-2.
- Full adder de 1 bit.

**Pruebas:** exhaustiva + casos límite + suite de regresión inicial. Primera vez que aparece **memoria canónica** para los resultados.

### Nivel 6 — Buses

**Propósito:** agrupar señales semánticamente. Las etiquetas `bus`, `main_bus`, `address_bus`, `data_bus` informan al simulador, visualizador y verificador.

**Tareas tipo:**
- Multiplexor de buses de 4 bits.
- Selector de bus.
- Demultiplexor de buses.

**Restricción:** los buses **no son una operación lógica nueva**. Son agrupación visual y semántica sobre señales que siguen siendo bits AND/OR/NOT-eables.

**Pruebas:** exhaustivas mientras sea viable + casos límite por bus (bus todo-cero, todo-uno, alternado).

### Nivel 7 — Aritmética pequeña

**Propósito:** sumadores, restadores, propagación de acarreo.

**Tareas tipo:**
- Full adder de 1 bit (refinamiento del nivel 5 con métricas más estrictas).
- Sumador de 2 bits con ripple carry.
- Restador de 2 bits.
- Comparador de 2 bits.

**Pruebas:** exhaustiva (16 a 256 combinaciones) + casos límite + comparación contra modelo aritmético de referencia.

### Nivel 8 — Aritmética ampliada

**Propósito:** versiones multi-bit. La parametrización aparece de verdad: `width = 4, 8, 16, 32`.

**Tareas tipo:**
- `four_bit_full_adder`.
- `eight_bit_full_adder`.
- `sixteen_bit_full_adder`.
- `thirty_two_bit_full_adder`.
- Restadores correspondientes.
- Comparadores N-bit.

**Pruebas:**

- N pequeño (4, 8 bits): exhaustiva si viable.
- N mayor (16, 32 bits): aleatoria con semilla + casos límite + comparación con modelo + regresión.

### Nivel 9 — Flags

**Propósito:** señales semánticas de estado aritmético.

**Tareas tipo:**
- Generar `zero_flag`, `carry_flag`, `overflow_flag`, `negative_flag` a partir de un sumador/restador.
- Verificar que las flags se activan exactamente cuando deben.

**Pruebas:** verificación por señal semántica + casos límite específicos (overflow positivo y negativo, cero exacto, etc.).

### Nivel 10 — ALU mínima

**Propósito:** combinar varias operaciones en una unidad seleccionable por opcode.

**Tareas tipo:**
- ALU 4-bit que ofrece: AND, OR, NOT, suma, resta (la unidad las ofrece **como operaciones implementadas con AND/OR/NOT**, no como primitivas nuevas).
- Selector de operación con flags asociadas.

**Pruebas:** exhaustiva por (opcode, operandos) si viable + aleatoria masiva + regresión + verificación por flag.

### Nivel 11 — Estado y reloj

**Propósito:** introducir el tiempo discreto. Las señales etiquetadas `clock`, `reset`, `enable` adquieren semántica temporal.

**Cuidado conceptual:** `clock` no es una primitiva. Es una señal cuyo **uso** activa el modo temporal del simulador.

**Tareas tipo:**
- Latch SR construido con NOR-equivalente expandido a AND/OR/NOT.
- D-latch.
- D-flip-flop (con `clock`).

**Pruebas:** secuencias temporales reproducibles + verificación de propiedades temporales (estabilidad, glitch-freedom dentro del modelo).

**Física (T-72):** cada compuerta tarda 1 unidad. En cada ciclo se aplican primero
los datos y, con el circuito en calma, después `clock` y `enable`. Un multiplexor
que se lee a sí mismo necesita su término de consenso (`d·q`) para no parpadear
al cambiar de selección.

### Nivel 12 — Memoria lógica

**Propósito:** estructuras de almacenamiento y lectura.

**Tareas tipo:**
- Registro de N bits.
- Banco de registros pequeño.
- Memoria direccionable mínima.
- Las piezas de una CPU: contador de programa, decodificador de instrucciones y
  acumulador (antes en el 13).

**Pruebas:** secuencias de escritura/lectura + casos límite (dirección 0, dirección máxima, escritura repetida, lectura sin escritura previa) + regresión.

### Nivel 13 — Una computadora

**Propósito:** que exista una computadora entera, hecha solo de compuertas, que
la IA diseña de arriba abajo: instrucciones, procesador, memoria, reloj,
cargador y programas (T-70, T-71).

**Problemas:** `eco`, `suma` y `maximo` sobre `n` (1…32) bytes, con pesos de
tiempo y energía propios (T-75). Se entrega **una sola computadora** con un
programa por problema (T-73, T-83); se teclea en los niveles 0–12, no aquí.

**Pruebas:** 32 entradas aleatorias con semilla nueva más 6 casos límite por
problema (T-77). Se aprueba resolviéndolo todo; tamaño, tiempo y energía frente
a la referencia humana premian o castigan, no bloquean (T-81). Detalle en
[computadora](../computadora/interno.md).

## Niveles posteriores

Del 14 en adelante, uno por entrega y con la misma computadora: memoria,
tiempo, saltos, memoria lenta, generalidad, concurrencia y energía
([diseño](../../proyecto/diseno-computadora.md) §9). Los niveles se abren en
orden (T-84).

## Criterios de avance curricular

El sistema solo avanza de nivel cuando cumple condiciones medibles:

1. **Tasa de éxito suficiente** sobre tareas del nivel (umbral configurable, p.ej. ≥ 95% de tareas superadas).
2. **Estabilidad en pruebas aleatorias** (mismo agente, mismas tareas, distintas semillas, mismo nivel de éxito).
3. **Ausencia de errores sistemáticos** (no fallar siempre el mismo tipo de caso límite).
4. **Reducción de acciones inválidas** (el validador rechaza menos del X% de acciones propuestas).
5. **Optimización estructural aceptable** (las soluciones no son grotescamente subóptimas; métricas del evaluador dentro de umbrales).
6. **Capacidad de explicar resultados** (el traductor humano puede generar explicaciones; el agente puede responder preguntas estructurales sobre sus soluciones).
7. **Desempeño consistente en regresiones** (no romper lo que ya funcionaba).
8. **Dominio de casos límite** específicos del nivel.
9. **Validación de señales semánticas** cuando aplique (los `carry`, `zero`, `overflow` se comportan como deben).
10. **Mejora frente a versiones históricas** cuando una tarea ya tiene oficial activo.
11. **Capacidad de superar pruebas proporcionales al nivel** completas.

Ninguno de estos criterios es individualmente suficiente. El conjunto es el filtro.

## Quién puede avanzar

- **Humanos** — el avance es informativo (qué desbloquea).
- **Búsqueda exhaustiva / SAT / heurísticas** — útil como baseline.
- **IA** — el caso central. Cada agente tiene su propio progreso curricular.

Los progresos no se mezclan automáticamente entre agentes. Cada uno demuestra dominio por su cuenta. (Se pueden compartir `.aoncir` y `.aonclg`, pero **el aprendizaje** es individual; ver el principio rector.)

## Política de retroceso

Si un agente, tras avanzar, empieza a fallar tareas que dominaba, el sistema **no le quita el avance**, pero registra la regresión y puede:

- Reabrir niveles previos como tareas de refresco.
- Marcar al agente como inestable.
- Pedir auditoría del modelo.

El avance no se anula porque el avance es un hecho histórico (se ganó en su momento); pero la habilidad puede degradarse y el sistema lo detecta.

---

## Matriz normativa de criterios de avance por nivel

> Esta matriz formaliza los umbrales por defecto que un agente debe cumplir para avanzar de un nivel a otro. Una tarea puede declarar umbrales más estrictos para sí misma, pero **nunca menos estrictos** que los del nivel. Los valores son orientativos y configurables por instalación; los **conceptos medidos** son fijos.

| Nivel | Tasa de éxito mínima (tareas obligatorias) | Estabilidad bajo distintas semillas | Tasa máxima L0 (acción inválida) | Casos límite obligatorios | Mejora estructural mínima respecto al baseline | Explicación humana requerida |
|-------|-------------------------------------------|------------------------------------|----------------------------------|---------------------------|------------------------------------------------|------------------------------|
| 0 | 100% sobre comprensión del mundo formal | — | — | — | — | No |
| 1 | 100% | ≥ 100% (espacio trivial) | ≤ 20% | todos | dentro del óptimo conocido | Opcional |
| 2 | ≥ 95% de las 16 funciones de 2 entradas | ≥ 95% | ≤ 15% | todos los de 2 entradas | dentro del óptimo conocido por función | Opcional |
| 3 | ≥ 90% | ≥ 90% | ≤ 15% | todos catalogados | dentro de 1.2× del óptimo conocido | Opcional |
| 4 | ≥ 90% (multi-salida) | ≥ 90% | ≤ 15% | todos catalogados | reutilización demostrada entre salidas | Recomendable |
| 5 | ≥ 90% (mux, comparador, full adder de 1 bit) | ≥ 90% | ≤ 12% | todos los del nivel | dentro de 1.3× del óptimo conocido | Recomendable |
| 6 | ≥ 90% (con buses) | ≥ 90% | ≤ 12% | todos catalogados por bus | preservación de etiquetas semánticas | Recomendable |
| 7 | ≥ 90% | ≥ 90% | ≤ 12% | aritméticos clave | propagación de carry estable | Sí |
| 8 | ≥ 88% (multi-bit) | ≥ 88% | ≤ 12% | todos por width | escalabilidad demostrada | Sí |
| 9 | ≥ 90% (flags) | ≥ 90% | ≤ 10% | flags en cada caso aritmético | flags coherentes con semántica | Sí |
| 10 | ≥ 85% (ALU completa) | ≥ 85% | ≤ 10% | todos los opcodes × valores extremos | reutilización entre opcodes | Sí |
| 11 | ≥ 85% (estado y reloj) | ≥ 85% | ≤ 10% | reset, enable, secuencias | sin glitches modelados | Sí |
| 12 | ≥ 85% (memoria) | ≥ 85% | ≤ 10% | direcciones extremas, secuencias | comportamiento determinista | Sí |
| 13 | 100% de los problemas | semilla nueva en cada entrega | — (no se teclea) | 6 por problema | ninguna: la referencia premia, no bloquea (T-81) | No |

### Notas sobre la matriz

1. **Tasa de éxito** se evalúa sobre el conjunto de **tareas obligatorias** del nivel. Las tareas opcionales no cuentan para el umbral pero sí registran progreso.
2. **Estabilidad** mide la consistencia bajo distintas semillas aleatorias de pruebas reproducibles; la tasa de éxito debe mantenerse dentro de una banda razonable entre semillas.
3. **Tasa L0** es el porcentaje de acciones que el validador rechaza por acción inválida (excluye intentos categóricamente prohibidos como XOR/NAND/etc., que producen penalización aparte). Una tasa L0 alta indica falta de comprensión del nivel.
4. **Mejora estructural mínima** respecto al baseline: el "baseline" es el oficial activo conocido al momento del avance. No promover, pero igualar dentro del rango indicado, es aceptable.
5. **Explicación humana requerida**: niveles ≥ 7 exigen que el traductor humano pueda generar explicación coherente del circuito producido por el agente (ver [11 — Capa de traducción humana](../../arquitectura/02-capas.md)).

## Catálogo de criterios complementarios (no exclusivos)

Además de la matriz, el sistema curricular puede aplicar:

- **Cobertura del espacio de tareas**: el agente debe haber intentado un mínimo de variantes/parámetros del nivel.
- **Diversidad de soluciones**: el agente no debe repetir literalmente la misma estructura para todas las tareas (anti-overfitting a un patrón).
- **Resolución de casos límite específicos** declarados por nivel.
- **Velocidad media de convergencia**: número medio de acciones hasta el cierre exitoso; mejora respecto a niveles previos.
- **Mantenimiento del dominio anterior**: el agente debe seguir pasando, con muestreo aleatorio, tareas de niveles inferiores ya superados.

## Plantilla normativa de criterios (formato Task)

Cuando una tarea declara sus criterios de avance específicos, usa este esquema (consistente con [12 — Especificación formal de tareas](12-especificacion-de-tareas.md)):

```
advancement_contribution: {
    required_for_level_pass:      true | false
    minimum_pass_rate_local:      0.0..=1.0
    edge_cases_blocking:          [CaseId]
    stability_minimum:            0.0..=1.0
    structural_thresholds:        {Metric -> Threshold}
    explanation_required:         true | false
    diversity_pool_assignment:    PoolId?
}
```

## Procedimiento de evaluación de avance

```
1.  Al cerrar cada episodio del agente en su nivel actual,
    el coordinador actualiza memoria curricular del agente.
2.  Cuando se alcanzan las tareas obligatorias intentadas:
    a. Calcular tasa de éxito local.
    b. Calcular estabilidad bajo distintas semillas.
    c. Calcular tasa L0.
    d. Comprobar casos límite obligatorios superados.
    e. Comprobar umbrales estructurales.
    f. Comprobar requisito de explicación si aplica.
    g. Comprobar diversidad si aplica.
    h. Comprobar mantenimiento de niveles previos.
3.  Si TODOS los criterios se cumplen ⇒ avance autorizado;
    el siguiente nivel se desbloquea.
4.  Si ALGUNO no se cumple ⇒ no avance; el sistema reporta cuál falta
    y registra en memoria curricular el motivo.
5.  Sin tiempos. Sin presión. El agente puede tomar el tiempo que necesite.
```

## Lo que el avance **nunca** implica

- Que el agente domine tareas de niveles futuros (debe demostrarlo en su momento).
- Que el agente pueda saltarse niveles (cada nivel requiere demostración).
- Que el agente pueda usar primitivas del nivel sin pasar por el validador.
- Que el agente reciba acceso a soluciones de tareas que aún no resolvió.
