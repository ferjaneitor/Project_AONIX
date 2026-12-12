# 03 — Formato `.aoncir`

<!-- estado:inicio -->
> **Estado de implementación** — revisado el 2026-12-11.
>
> Vigente para el modelo lógico. La sección "Decisión pendiente: representación física" está cerrada.
>
> | Sección o regla | Estado | Nota |
> |-----------------|--------|------|
> | "Decisión pendiente: representación física" | ⚠️ | Decidido: TOML 1.0.0 (T-01, docs/21) |
> | Reglas del grafo 1–3 (tipos, aridad) | ✅ | Aridad saltable con campos `pub` (H-04) |
> | Regla 4, 6, 9, 10 | ✅ | — |
> | Regla 5 (entrada = puerto o salida de otro nodo) | ❌ | H-03 |
> | Regla 7 (DAG) | ✅ | — |
> | Regla 8 (sin muertas en oficial activo) | ❌ | H-25 |
> | Hash canónico | ✅ | `blake3:`; depende de nombres internos (H-16) |
> | Operativa 1 (un oficial activo, pasa el verificador) | 🟡 | Uno solo sí; sin verificación (H-01) |
> | Operativa 2 (`predecessor`) | ❌ | No se escribe (H-06) |
> | Operativas 3–4 | ✅ | Histórico append-only, reemplazo atómico |
> | Operativa 5 (parser estricto) | 🟡 | Estricto con el grafo; `[meta]` sin validar (H-23) |
> | Pseudocódigo del parser (devuelve `meta`, `graph`, `hash`) | 🟡 | Devuelve solo el `Circuit`, sin meta ni hash |
>
> ✅ implementado · 🟡 parcial · ❌ el código lo incumple · ⬜ sin implementar · ⏸ en pausa · ⚠️ texto desactualizado
>
> Ver también: [`.aoncir` — interno](interno.md) · [hallazgos](../../revision/2026-12/02-hallazgos.md).
<!-- estado:fin -->

## Identidad del formato

**`.aoncir`** — **AON C**ircuit **I**ntermediate **R**epresentation.

AON = AND, OR, NOT.

Es el **documento técnico canónico** del circuito. Representa la verdad estructural oficial.

## Propósito

El `.aoncir` debe ser:

- **Único** como versión oficial activa por circuito y tamaño.
- **Canónico** — para un circuito lógicamente equivalente y con la misma estructura, la serialización produce el mismo hash.
- **Verificable** — el parser comprueba estructura, reglas absolutas y consistencia antes de aceptarlo.
- **Simulable** — directo: el simulador opera sobre el grafo parseado sin transformaciones adicionales.
- **Optimizable** — el evaluador puede leerlo, computar métricas y guiar optimización.
- **Visualizable** — Vulkan renderiza directamente desde la representación parseada.
- **Traducible** — humano e IA.
- **Comparable** — dos `.aoncir` se comparan por estructura, métricas y comportamiento.
- **Auditable** — cada campo es legible y trazable.
- **Expandido completamente a AND/OR/NOT** — el grafo no contiene jerarquía resuelta a primitivas distintas.

## Decisión pendiente: representación física

AONIX necesita una representación física concreta. Hay tres alternativas razonables; la decisión final corresponde al usuario.

### Alternativa A — Texto humano-legible (TOML/YAML/JSON, o DSL propio)

**Pros:** legible, diffable en git, fácil de auditar a mano.
**Contras:** más lento de parsear; tamaños grandes se vuelven pesados; necesita disciplina para mantener canonicidad.

### Alternativa B — Binario compacto

**Pros:** rápido, compacto, hash trivialmente reproducible.
**Contras:** opaco sin herramientas; difícil de auditar manualmente.

### Alternativa C — Doble cara: binario canónico + proyección textual generada

**Pros:** lo mejor de ambos mundos — el binario es la fuente de verdad; la proyección textual es para humanos y diff.
**Contras:** dos paths de parser, complejidad.

**Recomendación de diseño:** empezar con **Alternativa A en formato propio basado en TOML** durante fases iniciales (legibilidad y velocidad de iteración), con migración a **Alternativa C** cuando el sistema madure. La decisión final queda abierta para confirmación.

## Estructura lógica (independiente de representación física)

Un `.aoncir` describe:

```
1. Metadatos
   - nombre canónico (ej. four_bit_full_adder)
   - versión semántica
   - tamaño paramétrico (ej. width = 4)
   - autor (humano | agent_id | ai_model_id)
   - fecha de creación
   - hash canónico
   - hash del predecesor (si esta versión reemplaza una anterior)
   - nivel curricular asociado
   - tarea de origen (opcional)

2. Puertos
   - inputs: [ { name, semantic_tag?, group? } ]
   - outputs: [ { name, semantic_tag?, group? } ]

3. Señales internas
   - [ { id, semantic_tag?, group? } ]

4. Compuertas
   - [ { id, kind ∈ {AND, OR, NOT}, inputs: [signal_id], output: signal_id } ]

5. Conexiones (opcional, si no son derivables de inputs/output de gates)
   - [ { from: signal_id, to: signal_id } ]

6. Etiquetas semánticas (opcional)
   - grupos: [ { name, members: [signal_id], tag: bus|address_bus|data_bus|... } ]

7. Información de layout 2D
   - [ { signal_or_gate_id, x, y } ]      # opcional pero recomendado
   - regiones agrupadas: [ { name, bbox } ]

8. Especificación de comportamiento (referencia, opcional)
   - spec_id o spec inline (tabla de verdad, modelo de referencia)

9. Reporte de verificación
   - pruebas superadas: { suite_id, count, seed, timestamp }
   - métricas de evaluador: gate_count, depth, dead_signals, ...

10. Predecesores (cadena histórica)
    - [ hash_canónico_de_versión_anterior, ... ]
```

## Reglas estructurales del grafo

El grafo extraído de un `.aoncir` debe cumplir, sin excepción:

1. Todo nodo es de tipo `AND`, `OR` o `NOT`. **Cualquier otro tipo invalida el archivo.**
2. Todo `NOT` tiene aridad de entrada **exactamente 1**.
3. Todo `AND` y todo `OR` tienen aridad de entrada **exactamente 2** (regla normativa de Fase 1; ver [01 — Reglas absolutas](../../proyecto/01-reglas-absolutas.md)).
4. Toda señal está definida antes de ser usada (no hay referencias colgantes).
5. Toda señal usada como entrada de algún nodo proviene de:
   - un puerto de entrada del circuito, **o**
   - la salida de otro nodo.

   **Las constantes lógicas (`0`, `1`) no son fuentes primitivas de señal en Fase 1.** Un circuito que necesite producir un valor constante debe construirlo (por ejemplo, `y = a AND NOT a` para constante 0, o `y = a OR NOT a` para constante 1), lo cual lo convierte en tarea legítima de aprendizaje (ver tareas `constant_zero` y `constant_one` del nivel 1 en [20 — Catálogo](../../subsistemas/curriculo/20-catalogo-tareas-0-5.md)). Una futura excepción explícita y auditada podría reintroducir constantes; hasta entonces, no existen como fuentes primitivas.
6. Toda salida del circuito se asigna a alguna señal existente.
7. El grafo es un DAG. No hay ciclos salvo cuando el nivel lo permite explícitamente (estructuras de memoria con feedback gobernado por `clock`), y en ese caso la "rotura" del ciclo está documentada en el archivo.
8. No hay señales muertas en la versión oficial activa (las muertas pueden existir en versiones experimentales, pero el verificador rechaza promoverlas a oficiales).
9. Los nombres de señal son únicos dentro del archivo.
10. Los IDs internos son estables y deterministas (forman parte del hash canónico).

## Hash canónico

El hash canónico de un `.aoncir` se calcula sobre:

1. La topología del grafo (nodos + aristas) en orden canónico (ordenamiento topológico determinista con desempate por nombre).
2. El mapeo de puertos.
3. El conjunto de etiquetas semánticas (orden lexicográfico).
4. **No incluye:** layout 2D, metadatos de autor/fecha, ni reporte de verificación.

Dos `.aoncir` con el mismo hash canónico son **estructuralmente equivalentes**. La equivalencia de comportamiento se decide independientemente por el verificador.

## Esqueleto ilustrativo (no normativo)

Esqueleto **alineado con la sintaxis física aprobada** ([21 — Sintaxis física de `.aoncir`](21-sintaxis.md)): arrays de tablas `[[ports.inputs]]` / `[[ports.outputs]]` para preservar el orden de aparición como contrato formal del vector, identificadores explícitos sin abreviaturas, y `bit_position` opcional para buses futuros.

```toml
[format]
format_version = "1.0.0"

[meta]
name           = "one_bit_full_adder"
version        = "1.0.0"
parameters     = { width = 1 }
level          = 5
hash_canonical = "blake3:..."
predecessor    = ""
created_at     = "2026-05-11T19:20:00Z"

# Orden de aparición = contrato del InputVector:
# [ operand_a, operand_b, carry_input ]

[[ports.inputs]]
name         = "operand_a"
semantic_tag = "operand_bit"
group        = ""

[[ports.inputs]]
name         = "operand_b"
semantic_tag = "operand_bit"
group        = ""

[[ports.inputs]]
name         = "carry_input"
semantic_tag = "carry"
group        = ""

# Orden de aparición = contrato del OutputVector:
# [ sum_output, carry_output ]

[[ports.outputs]]
name         = "sum_output"
semantic_tag = "sum_bit"
group        = ""

[[ports.outputs]]
name         = "carry_output"
semantic_tag = "carry"
group        = ""

[[signals]]
id = "operand_b_negated"
[[signals]]
id = "operand_a_and_operand_b_negated"
# ... más señales internas

[[gates]]
id     = "g1"
kind   = "NOT"
inputs = ["operand_b"]
output = "operand_b_negated"

[[gates]]
id     = "g2"
kind   = "AND"
inputs = ["operand_a", "operand_b_negated"]
output = "operand_a_and_operand_b_negated"

# ... el grafo completo expandido a AND/OR/NOT.
# Ninguna compuerta xor / nand / nor / xnor aparece en ningún nivel.

[verification]
result = "PASS"
suites = [
    { id = "exhaustive_suite_8cases", version = "1.0.0", passed = 8, total = 8, seed = "" },
]

[metrics]
gate_count   = { AND = 6, OR = 3, NOT = 4, TOTAL = 13 }
depth        = 5
dead_signals = 0
```

## Reglas operativas

1. **Un `.aoncir` oficial activo por circuito y tamaño.** Si existe `four_bit_full_adder.aoncir` oficial, una propuesta nueva solo puede reemplazarlo si pasa el verificador en el nivel correspondiente y mejora bajo los criterios del evaluador.
2. **Reemplazo trazable.** El campo `predecessor` registra el hash canónico de la versión anterior. La versión reemplazada se mueve a memoria histórica (ver [05 — Memorias](../../subsistemas/memoria/05-sistema-de-memorias.md)).
3. **Nunca se borra historia.** La versión histórica permanece disponible para auditoría, comparación y entrenamiento.
4. **Inmutabilidad del archivo activo.** Un `.aoncir` oficial activo no se edita en sitio. Se crea uno nuevo y se reemplaza atómicamente.
5. **Parser estricto.** Cualquier desviación de las reglas estructurales hace fallar el parser. No hay "modo permisivo".

## Lo que un `.aoncir` **no** contiene

- Información de aprendizaje (eso va en `.aonclg`).
- Trayectoria del agente que lo construyó.
- Recompensas, errores comunes, casos fallidos.
- Comentarios libres sin estructura semántica.
- Compuertas distintas de AND, OR, NOT, en ningún nivel del archivo.

## Validación del parser

Pseudocódigo del flujo de carga:

```
parse(bytes) {
    structure   = deserialize(bytes)             // sintaxis válida del formato
    check_meta(structure.meta)                   // campos obligatorios
    graph       = build_graph(structure)         // nodos y aristas
    enforce_R2(graph)                            // todo nodo ∈ {AND, OR, NOT}
    enforce_arity(graph)                         // aridades correctas por tipo
    enforce_dag(graph)                           // sin ciclos (o ciclos permitidos)
    enforce_no_dangling(graph)                   // sin referencias colgantes
    enforce_named_ports(structure.ports)         // puertos correctamente declarados
    enforce_unique_signal_names(structure)       // nombres únicos
    h           = canonical_hash(graph)          // hash canónico
    return Circuit { meta, graph, hash: h }
}
```

Cualquier fallo aborta la carga y reporta el error con localización exacta.

## Versiones del formato

El formato `.aoncir` lleva un campo `format_version` propio (separado de la versión del circuito). Cambios incompatibles incrementan major. Los parsers retrocompatibles deben soportar versiones anteriores hasta donde sea razonable.
