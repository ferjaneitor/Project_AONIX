"""Insert or replace the implementation-status block at the top of each normative doc.
Run from the repo root. Idempotent: replaces an existing block between the markers."""
import posixpath, re

START, END = "<!-- estado:inicio -->", "<!-- estado:fin -->"
HALL = "docs/revision/2026-12/02-hallazgos.md"
LEGEND = "✅ implementado · 🟡 parcial · ❌ el código lo incumple · ⬜ sin implementar · ⏸ en pausa · ⚠️ texto desactualizado"

# path -> (resumen, [(sección o regla, estado, nota)], enlaces extra [(texto, ruta desde repo)])
BLOCKS = {
"docs/proyecto/00-vision.md": (
    "Vigente. Es la norma de más alto nivel; todo lo demás se mide contra ella.",
    [("Módulos deterministas (validador, simulador, verificador, evaluador, pruebas, memoria)", "✅", "Todos existen, coordinador incluido"),
     ("\"Si pasa, gana. Si no pasa, no entra\"", "✅", "La memoria solo acepta `Verified`"),
     ("AONIX funciona sin IA", "✅", "Todo es determinista; no hay ninguna dependencia de IA"),
     ("Currículo y traducción humana", "✅", "Fases 7 y 8"),
     ("Traducción para IA y visualización", "✅", "Fases 9 y 11")],
    [("Subsistemas", "docs/subsistemas/README.md")]),
"docs/proyecto/01-reglas-absolutas.md": (
    "Vigente. R2 está impuesta por tipos en todo el código; R1 (2D) se cumple en la capa de visualización.",
    [("R2 — solo AND, OR, NOT", "✅", "`GateKind` es un enum cerrado de 3 variantes; parser, validador, simulador y optimizador lo respetan"),
     ("R2 — aridad estricta", "✅", "`Gate::new` es la única forma de crear una compuerta"),
     ("R1 — mundo 2D", "✅", "Disposición 2D determinista en `aonix-vis`; `[layout]` se conserva"),
     ("Mecanismo 1 — validador de acciones", "✅", "`Action::create_gate` rechaza XOR/NAND/NOR/XNOR"),
     ("Mecanismo 2 — parser", "✅", "`UnknownGateKind`"),
     ("Mecanismo 3 — verificador niega el sello", "🟡", "No comprueba R1/R2 explícitamente; los tipos lo hacen innecesario para R2"),
     ("Mecanismo 4 — memoria canónica", "✅", "Solo guarda `Circuit`, que no puede contener otra primitiva"),
     ("Mecanismos 5–6 — coordinador, traductor IA", "✅", "`aonix-coord` y `aonix-trans-ai`"),
     ("Mecanismo 7 — tests de regla absoluta", "✅", "Fixtures `kind_xor`, `kind_nand`, `kind_nor`, `kind_xnor` y tests del optimizador")],
    [("Modelo de circuito — interno", "docs/subsistemas/modelo-circuito/interno.md")]),
"docs/proyecto/11-roadmap.md": (
    "Vigente como plan. Estado real de cada fase en el progreso. Texto corregido el 2026-12-11 (D-11).",
    [("Fases 1–6", "✅", "Criterios re-ejecutados a 4 y 8 bits (H-20)"),
     ("Fase 7", "✅", "Niveles 0–5 (`aonix-curriculum`)"),
     ("Fase 8", "✅", "`aonix-trans-human`"),
     ("Fase 9", "✅", "`aonix-trans-ai`"),
     ("Fase 10", "✅", "`aonix-coord`"),
     ("Fase 11", "✅", "Visor Vulkan (`aonix-viewer`) y página HTML"),
     ("Fase 12", "✅", "Niveles 6–10"),
     ("Fase 13", "✅", "Cables de realimentación y niveles 11–13"),
     ("Fase 14", "🟡", "Primera tanda: fuzzing, cadenas largas, etiquetas")],
    [("Progreso", "docs/proyecto/progreso.md"), ("Decisiones", "docs/proyecto/decisiones.md"), ("Plan de migración", "docs/revision/2026-12/05-plan-de-migracion.md")]),
"docs/proyecto/glosario.md": (
    "Vigente. Los términos nuevos de la revisión (`Netlist`, `Verified`, `CircuitDocument`) son propuestas y no son normativos hasta que se implementen.",
    [("Vulkan — backend pendiente", "✅", "Decidido: `wgpu` (P-01)")],
    []),
"docs/arquitectura/02-capas.md": (
    "Vigente como norma de responsabilidades. La sección de mapeo a crates está desactualizada.",
    [("Capas 1–13 y 15", "✅", "Implementadas; detalle en el README de arquitectura"),
     ("Capa 14 (auditoría)", "⬜", "Sin herramientas; ver la norma 25"),
     ("Capa 5 — modos 1 y 2 (y tabla exhaustiva)", "✅", "Modos 3–6 sin implementar"),
     ("Regla de dependencia 6 (solo el coordinador muta la memoria canónica, vía verificador)", "🟡", "El coordinador y la partida humana promocionan, ambos con `Verified`"),
     ("\"Implementación en Rust (mapeo previsto)\"", "⚠️", "El workspace real tiene además `aonix-opt`, `aonix-viewer` y la facade `aonix`; no hay `aonix-test` ni `aonix-audit`")],
    [("Arquitectura implementada", "docs/arquitectura/README.md")]),
"docs/arquitectura/13-aceptacion.md": (
    "Vigente. Las tareas, el coordinador y la visualización ya existen; varias puertas siguen sin comprobarse como tales.",
    [("1–2 (R2, aridad)", "✅", "—"),
     ("4 (subcircuitos)", "⬜", "No hay subcircuitos; el 2D lo cubre `aonix-vis`"),
     ("5 (toda entrada proviene de puerto o de otro nodo)", "✅", "`UndrivenSignal`"),
     ("6, 7, 9", "✅", "—"),
     ("8 (DAG)", "✅", "El lazo temporal se rompe en los cables de `[temporal]`"),
     ("10–11 (parser, versión)", "✅", "—"),
     ("12 (metadatos obligatorios)", "🟡", "Exige y valida `name`, `version`, `level`; no `created_at`"),
     ("13 (hash declarado = calculado)", "✅", "`HashMismatch`"),
     ("14 (simulable)", "✅", "Todo `Circuit` construido se puede simular"),
     ("15–16 (visualizable, traducible)", "✅", "`aonix-vis` y `aonix-trans-human`"),
     ("17–24 (verificación)", "🟡", "Exhaustiva ≤ 20, muestreo por encima y secuencias (tareas temporales); sin propiedades ni señales semánticas"),
     ("25 (umbrales del evaluador)", "⬜", "—"),
     ("26 (sin señales muertas en oficial activo)", "✅", "`RejectedDeadSignals`"),
     ("27 (sin regresión contra oficial activo)", "✅", "Debe computar lo mismo en todas las entradas"),
     ("28 (mejora estricta por `ranking_order`)", "🟡", "Mejora estricta y ranking por defecto de la norma; no hay tareas que declaren el suyo"),
     ("29 (re-verificación tras optimizar)", "🟡", "El optimizador comprueba equivalencia con el original; la memoria no re-verifica"),
     ("30 (reemplazo atómico)", "✅", "Bloqueo por clave, `sync_all` y `rename`"),
     ("31 (primera versión: basta puertas 1 y 2)", "🟡", "Verificada y sin señales muertas; no hay tarea que fije su especificación")],
    [("Memoria — interno", "docs/subsistemas/memoria/interno.md")]),
"docs/arquitectura/14-rechazo.md": (
    "Vigente. Los niveles L0 y L3 existen en parte; L1, L2 y L4 como resultados; L5 no se comprueba como nivel propio.",
    [("L0 — causas 1, 5–10", "✅", "`ValidationError` en `aonix-validate`"),
     ("L0 — causas 2–4, 16–18", "✅", "No hay forma de expresar esas acciones (no existen en `Action`)"),
     ("L0 — causas 11–15, 19–22", "⬜", "Necesitan tipos de señal, layout, tareas o episodios"),
     ("L1 — verificador", "✅", "`Decision::Fail` con casos fallidos"),
     ("L2 — evaluador", "🟡", "`compare` / `is_strictly_better`; sin retroalimentación estructurada"),
     ("L3 — causas 1–9", "✅", "`AonixError`; además `MultipleDrivers` y `UndrivenSignal`"),
     ("L3 — causas 10–11 (hash, predecesor)", "🟡", "Hash sí; predecesor no se comprueba"),
     ("L3 — causa 12 (layout)", "⬜", "—"),
     ("L3 — causa 13 (etiquetas)", "🟡", "Desconocidas y conflictos por nivel; falta endianness (H-26)"),
     ("L4 — promoción", "🟡", "Resultados `Rejected*` de la memoria; sin conflicto de concurrencia ni políticas de tarea"),
     ("L5 — tareas", "🟡", "Las tareas y sus condiciones existen; sin retroalimentación de nivel L5")],
    [("Validador — interno", "docs/subsistemas/validador/interno.md")]),
"docs/formatos/aoncir/03-especificacion.md": (
    "Vigente para el modelo lógico. Representación física decidida (TOML); texto corregido el 2026-12-11 (D-11).",
    [("Reglas del grafo 1–3 (tipos, aridad)", "✅", "—"),
     ("Regla 4, 6, 9, 10", "✅", "—"),
     ("Regla 5 (entrada = puerto o salida de otro nodo)", "✅", "`UndrivenSignal`"),
     ("Regla 7 (DAG)", "✅", "—"),
     ("Regla 8 (sin muertas en oficial activo)", "✅", "—"),
     ("Hash canónico", "✅", "`blake3:`; la memoria deduplica además por forma"),
     ("Operativa 1 (un oficial activo, pasa el verificador)", "✅", "—"),
     ("Operativa 2 (`predecessor`)", "✅", "La memoria lo escribe"),
     ("Operativas 3–4", "✅", "Histórico append-only, reemplazo atómico"),
     ("Operativa 5 (parser estricto)", "✅", "Grafo, `[meta]` y hash declarado"),
     ("Pseudocódigo del parser (devuelve `meta`, `graph`, `hash`)", "✅", "`parse_document`; el hash se calcula con `hash_canonical`")],
    [("`.aoncir` — interno", "docs/formatos/aoncir/interno.md")]),
"docs/formatos/aoncir/21-sintaxis.md": (
    "Vigente; es la sintaxis implementada (TOML 1.0.0). Varias validaciones del parser no se aplican. Texto corregido el 2026-12-11 (D-10, D-11).",
    [("\"Propuesta para fase inicial\"", "⚠️", "Adoptada e implementada"),
     ("Sección `[meta]` — reglas de valores (`name`, nombres reservados, `status`, `parameters`)", "✅", "`InvalidMeta`"),
     ("`hash_canonical` sin `predecessor`", "✅", "Texto corregido (D-10); el código ya lo hacía así"),
     ("P.1 orden de puertos", "✅", "—"),
     ("P.2 atributos de puerto (`semantic_tag` y `group` opcionales)", "✅", "Texto corregido (D-11)"),
     ("P.3 al menos una salida", "✅", "—"),
     ("P.4 `bit_position` único y contiguo, LSB-first", "✅", "—"),
     ("P.5 validaciones de puertos", "✅", "—"),
     ("Validación 3 (secciones obligatorias; `[[gates]]` opcional)", "✅", "Texto corregido (D-11)"),
     ("Validaciones 4, 8–10, 12–14, 17–19", "✅", "—"),
     ("Validaciones 5, 7 y 15 (nombre, estado, hash)", "✅", "—"),
     ("Validación 6 (prefijo de compuerta derivada en el nombre)", "⬜", "La norma la deja abierta"),
     ("Validación 16 (predecesor accesible)", "⬜", "El parser no consulta la memoria"),
     ("Validación 11 (señales sin uso)", "❌", "Se aceptan; no hay canal de warnings"),
     ("Validación 20 (warning por `bit_position` suelto)", "🟡", "Se ignora sin warning"),
     ("Validación 1 (UTF-8, BOM)", "⬜", "No comprobado"),
     ("`[verification]`, `[metrics]` \"rellenadas por verificador/evaluador\"", "⬜", "Se aceptan y nunca se escriben"),
     ("`[[gates]]` reglas 5–7", "✅", "Ajustadas al código (D-12)"),
          ("Un solo productor por señal", "✅", "Se exige (`MultipleDrivers`)"),
     ("Hash BLAKE3", "✅", "Adoptado; la decisión \"BLAKE3 vs SHA-256\" puede cerrarse")],
    [("`.aoncir` — interno", "docs/formatos/aoncir/interno.md")]),
"docs/formatos/aoncir/24-etiquetas-semanticas.md": (
    "Vigente. Catálogo y reglas implementados; faltan los avisos de U.2.",
    [("Categorías 1–5 y 7 (26 etiquetas)", "✅", "`SemanticTag`"),
     ("`clock_edge_marker` (reservada)", "✅", "El parser la rechaza, como debe"),
     ("Categoría 6 (7 tipos de grupo)", "✅", "`SemanticGroupKind`"),
     ("Categoría 8 y `instruction_bus`", "✅", "Desde el nivel 13"),
     ("U.1 una etiqueta o vacío", "✅", "Por construcción"),
     ("U.2 coherencia familia → etiqueta (warning)", "⬜", "El circuito no declara familia: habría que adivinarla por el nombre"),
     ("U.3 conservación bajo optimización", "✅", "—"),
     ("U.4 etiquetas en el hash", "✅", "—"),
     ("U.6–U.7 `bit_position`, LSB-first", "✅", "—"),
     ("C.1 conflictos directos", "✅", "Imposibles: una señal lleva a lo sumo una etiqueta"),
     ("C.2 conflictos por nivel", "✅", "En archivos con `[meta]`"),
     ("C.3 compatibilidad miembro → grupo", "✅", "Regla B2 del validador de documento"),
     ("Un solo `clock`", "✅", "—"),
     ("Endianness coherente entre grupos", "✅", "Una sola convención y ningún campo para cambiarla"),
     ("Extensión por namespace", "✅", "Ninguno registrado: se rechaza toda etiqueta `ns:nombre`")],
    [("Modelo de circuito — interno", "docs/subsistemas/modelo-circuito/interno.md")]),
"docs/formatos/aonclg/04-especificacion.md": (
    "Parcial: registro TOML con pasos, recompensas y resultado, reproducible.",
    [], []),
"docs/formatos/aonclg/17-relacion-con-aoncir.md": (
    "Parcial: el registro apunta al circuito por hash y lo incluye.",
    [],
    []),
"docs/subsistemas/validador/08-acciones-y-recompensas.md": (
    "Vigente. Acciones de construcción, lista legal y recompensa implementadas.",
    [("`create_gate_AND/OR/NOT`", "✅", "Como `Action::CreateGate { kind }`"),
     ("`declare_signal`, `assign_output`, `stop_construction`", "✅", "—"),
     ("`delete_dead_signal`", "✅", "Texto corregido para describir lo que hace el código (D-11)"),
     ("`delete_gate`", "✅", "Texto corregido (D-11); no hay acciones por lotes"),
     ("`connect`", "⬜", "No hace falta con la representación actual"),
     ("Acciones de control e introspección", "🟡", "`test`, `why`, `stop`; sin optimizar ni visualizar"),
     ("Acciones prohibidas", "✅", "No se pueden expresar en `Action`"),
     ("Lista explícita de acciones legales", "✅", "`BuildState::legal_actions`; a la IA, descrita como producto (T-62)"),
     ("Función de recompensa", "✅", "`aonix-trans-ai`")],
    [("Validador — interno", "docs/subsistemas/validador/interno.md")]),
"docs/subsistemas/verificador/07-pruebas-y-verificacion.md": (
    "Vigente. Implementadas la verificación exhaustiva y las suites básicas; no la composición completa de la decisión.",
    [("Exhaustiva (≤ 20 entradas)", "✅", "Coincide con la tabla de umbrales"),
     ("Aleatoria reproducible", "✅", "`SplitMix64` con semilla"),
     ("Casos límite", "🟡", "Solo los universales; por familia no (docs/22)"),
     ("Regresión automática", "✅", "`run_recorded_suite` la guarda en un archivo"),
     ("Propiedades, modular, incremental, por señal semántica", "⬜", "La verificación temporal sí existe (`verify_sequence`)"),
     ("Umbrales de cobertura aleatoria", "✅", "El optimizador usa los mínimos por encima de 20 entradas y lo declara"),
     ("Composición de la decisión final", "⬜", "Necesita tareas (suites requeridas, propiedades, regresión contra oficial)"),
     ("Matriz por nivel", "🟡", "La aplica el currículo; no el verificador")],
    [("Verificador — interno", "docs/subsistemas/verificador/interno.md"), ("Pruebas — interno", "docs/subsistemas/pruebas/interno.md")]),
"docs/subsistemas/pruebas/22-casos-limite.md": (
    "Vigente como catálogo. Solo están implementados los casos universales (todo 0, todo 1, un bit encendido o apagado, alternados).",
    [("Universales transversales", "🟡", "`edge_cases(n)` cubre una parte"),
     ("Familias (booleana, multi-salida, mux, comparadores, sumadores, buses, flags, reloj)", "⬜", "—"),
     ("Mapeo a suites", "⬜", "—")],
    [("Pruebas — interno", "docs/subsistemas/pruebas/interno.md")]),
"docs/subsistemas/optimizador/15-reglas.md": (
    "Vigente. 9 transformaciones implementadas.",
    [("Transformaciones legítimas", "🟡", "A.1–A.3, B.1–B.4, C.2, D.2, D.4, E.1, F.1, G.1 (ver docs/23)"),
     ("Transformaciones prohibidas", "✅", "Imposibles por tipos"),
     ("Garantía de preservación", "🟡", "Contra el original: exhaustiva ≤ 20 entradas; muestreo declarado por encima"),
     ("Pipeline — orden \"eliminaciones primero\"", "⚠️", "El código aplica las reescrituras y al final A.1; cada reescritura poda lo que deja muerto"),
     ("Pipeline — punto fijo, retroceso ante regresión", "✅", "Tope de 1 000 iteraciones"),
     ("Memoria de optimización", "🟡", "Solo `OptReport.log` en memoria del proceso"),
     ("Conservación de etiquetas y grupos", "✅", "—"),
     ("Optimización temporal", "⬜", "—")],
    [("Optimizador — interno", "docs/subsistemas/optimizador/interno.md")]),
"docs/subsistemas/optimizador/23-transformaciones.md": (
    "Vigente como catálogo. 9 reglas cubren 13 de las 25 transformaciones.",
    [("A.1 `dead_signal_elimination`", "✅", "—"),
     ("A.3 `double_negation_elimination`", "✅", "—"),
     ("B.1 `idempotence`", "✅", "—"),
     ("E.1 `common_subexpression_elimination`", "✅", "Conmutativa"),
     ("A.2 `redundant_gate_elimination`", "✅", "Por tabla de verdad, hasta 16 entradas"),
     ("B.2–B.4 identidad, aniquilación y absorción; G.1", "✅", "Caen en A.2: la señal que queda ya existía"),
     ("C.2 `de_morgan_pull`, D.2 y D.4 factorización", "✅", "Solo si las compuertas internas no las lee nadie más"),
     ("F.1 `narrow_to_balanced_tree`", "✅", "Rotando cadenas, de una en una, mientras baje la profundidad total"),
     ("B.5, C.1, C.3, D.1, D.3, E.2, F.2, F.3, G.2, H.2, I.1", "⬜", "—"),
     ("H.1 `gate_arity_collapse`", "✅", "Deshabilitada, como dice la norma")],
    [("Optimizador — interno", "docs/subsistemas/optimizador/interno.md")]),
"docs/subsistemas/memoria/05-sistema-de-memorias.md": (
    "Vigente como diseño. Implementadas 3 de 10 memorias.",
    [("1 canónica, 2 histórica, 4 experimental", "✅", "`aonix-memory`"),
     ("3, 5–10", "⬜", "El progreso y el `.aonclg` cubren parte de la curricular y la de aprendizaje"),
     ("Reglas inviolables", "✅", "Un oficial activo, sin borrado y con verificación previa"),
     ("Almacenamiento físico: archivos planos, sin DB", "✅", "Texto corregido (D-11)")],
    [("Memoria — interno", "docs/subsistemas/memoria/interno.md")]),
"docs/subsistemas/memoria/18-operativa-vs-no-operativa.md": (
    "Vigente como diseño. Los agentes existen y su estado no lee la memoria; no hay memorias no operativas separadas.",
    [], []),
"docs/subsistemas/memoria/19-versionado.md": (
    "Vigente. Implementado el núcleo (un oficial activo, histórico append-only, mejora estricta, dedupe por hash); falta la trazabilidad.",
    [("V.1 unicidad del oficial activo", "✅", "Sin bloqueo entre procesos (H-18)"),
     ("V.2 historial append-only", "✅", "—"),
     ("V.3 promoción atómica", "🟡", "1–2 sí (con ranking por defecto); 3 sin `archived_at`/`superseded_by`; 4 sí; 5–7 no"),
     ("V.4 no degradar", "✅", "Verificación, misma función y mejora estricta"),
     ("V.5 sin reversión automática", "✅", "—"),
     ("V.6 trazabilidad", "🟡", "Hash y `predecessor` sí; no sucesor, informe ni métricas"),
     ("V.7 versiones paramétricas independientes", "✅", "`CircuitKey { name, parameters }`"),
     ("V.8 coherencia de familia", "⬜", "—"),
     ("Ranking por defecto (`…, fan_out_max, …`)", "✅", "Sin `complexity_visual`"),
     ("Concurrencia", "✅", "Bloqueo por clave"),
     ("Hashing y deduplicación", "✅", "Por `hash_form`: no depende de nombres internos"),
     ("Re-verificación periódica, estados `degraded`/`withdrawn`", "⬜", "—")],
    [("Memoria — interno", "docs/subsistemas/memoria/interno.md")]),
"docs/subsistemas/curriculo/06-sistema-curricular.md": (
    "Niveles 0–13 implementados (Fases 7, 12 y 13).",
    [("Matriz de avance, niveles 0–5", "✅", "Ver el interno del currículo"),
     ("Explicación humana", "✅", "`aonix::explain` explica cualquier circuito"),
     ("Estabilidad, diversidad, repaso de niveles", "⬜", "Criterios complementarios"),
     ("Política de retroceso", "🟡", "Un nivel abierto no se cierra; no hay avisos")], []),
"docs/subsistemas/curriculo/12-especificacion-de-tareas.md": (
    "Parcial: `Task` existe para los niveles 0–13. De las cinco formas de `Specification`, el código tiene tres y las máquinas temporales.",
    [("`TruthTable { rows, coverage }`", "✅", "—"),
     ("`ReferenceFunction { impl: software_function_id }`", "🟡", "Implementada como puntero a función, no por id (H-09)"),
     ("`ReferenceCircuit`", "✅", "Guarda el circuito, no su hash"),
     ("`PropertyList`, `TemporalSpec`", "⬜", "Lo temporal son máquinas de referencia del currículo, no una forma de `Specification`"),
     ("`Task`", "🟡", "Id, nombre, puertos, grupos, tabla y mínimo; sin etiquetas, límites ni hash"),
     ("`SuccessCriteria`, `FailureCriteria`", "🟡", "Fijos por nivel, no por tarea"),
     ("`AgentVisibilitySet`", "🟡", "Un conjunto fijo por defecto en `aonix-trans-ai`"),
     ("Un campo desconocido invalida la tarea", "✅", "—")],
    [("Verificador — interno", "docs/subsistemas/verificador/interno.md")]),
"docs/subsistemas/curriculo/20-catalogo-tareas-0-5.md": (
    "Implementado: las 41 tareas están en `crates/aonix-curriculum/catalog`.",
    [("Suites, propiedades y modelos de referencia", "✅", "Cubiertos por la tabla completa (T-38)"),
     ("Versión y hash canónico por tarea", "⬜", "Fase 11")],
    []),
"docs/subsistemas/traduccion-ia/16-limites-de-visibilidad.md": (
    "Parcial: el estado por defecto está implementado; los modos de estudio, no.",
    [("Lo que nunca se ve", "✅", "El estado no lee la memoria"),
     ("Modos de estudio", "⬜", "—")], []),
"docs/subsistemas/visualizacion/09-visualizacion-vulkan.md": (
    "Implementado en lo principal (`aonix-viewer`); ver en el interno lo que falta.",
    [("Persistencia del layout en `[layout]`", "✅", "Se conserva al reescribir (D-7)"),
     ("Trazar un camino entrada→salida; reproducir un `.aonclg`", "✅", "En el visor Vulkan")], []),
"docs/subsistemas/coordinador/10-coordinador.md": (
    "Implementado (Fase 10), sin límite de tiempo ni visualización.",
    [("\"Único que muta la memoria canónica\"", "🟡", "La partida humana promociona por sí misma"),
     ("Flujo de episodio", "✅", "`Coordinator::run`"),
     ("Límite de tiempo, visualización", "⬜", "—")], []),
"docs/subsistemas/auditoria/25-auditoria-humana.md": (
    "Vigente como política para personas. No hay herramientas que la apliquen.",
    [("Cambios S0 no auditables (reglas absolutas)", "✅", "Respetado: `GateKind` no se ha ampliado")], []),
}


def block(path, summary, rows, links):
    rel = lambda target: posixpath.relpath(target, posixpath.dirname(path))
    lines = [START, "> **Estado de implementación** — revisado el 2026-12-11.", ">",
             f"> {summary}"]
    if rows:
        lines += [">", "> | Sección o regla | Estado | Nota |", "> |-----------------|--------|------|"]
        lines += [f"> | {s} | {e} | {n} |" for s, e, n in rows]
        lines += [">", f"> {LEGEND}"]
    refs = [f"[{t}]({rel(p)})" for t, p in links] + [f"[hallazgos]({rel(HALL)})"]
    lines += [">", "> Ver también: " + " · ".join(refs) + ".", END]
    return "\n".join(lines)


for path, (summary, rows, links) in BLOCKS.items():
    text = open(path, encoding="utf-8", newline="").read()
    nl = "\r\n" if "\r\n" in text else "\n"
    new_block = block(path, summary, rows, links).replace("\n", nl)
    if START in text:
        text = re.sub(re.escape(START) + ".*?" + re.escape(END), lambda m: new_block, text, flags=re.S)
    else:
        lines = text.split(nl)
        idx = next(i for i, line in enumerate(lines) if line.startswith("# "))
        lines[idx + 1:idx + 1] = ["", new_block]
        text = nl.join(lines)
    open(path, "w", encoding="utf-8", newline="").write(text)
    print("ok", path)
