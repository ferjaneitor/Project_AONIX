# Arquitectura

| Documento | Contenido |
|-----------|-----------|
| [02 — Capas](02-capas.md) | Las 15 capas funcionales, sus responsabilidades y las reglas de dependencia (norma) |
| [13 — Aceptación](13-aceptacion.md) | Puertas que un circuito debe superar para ser solución y para ser oficial activo |
| [14 — Rechazo](14-rechazo.md) | Niveles de rechazo L0–L5, qué módulo rechaza y con qué retroalimentación |

Este README describe la arquitectura **tal como está implementada hoy**. La
arquitectura objetivo está en
[revision/2026-12/04-arquitectura-propuesta.md](../revision/2026-12/04-arquitectura-propuesta.md).

## Capas → crates

| Capa | Nombre | Crate | Estado |
|------|--------|-------|--------|
| 1 | Mundo lógico | `aonix-core` (`circuit_model`) | Implementada |
| 2 | `.aoncir` | `aonix-core` (`format::aoncir`) | Implementada |
| 3 | `.aonclg` | `aonix-trans-ai` | Registro de intentos en TOML |
| 4 | Validador de acciones | `aonix-validate` | Implementada |
| 5 | Simulador | `aonix-sim` | Implementada (único, lote, exhaustivo, temporal) |
| 6 | Verificador | `aonix-verify` | Implementada (exhaustiva; `Verified`) |
| 7 | Evaluador estructural | `aonix-eval` | Implementada |
| 8 | Pruebas escalables | `aonix-verify` (`suite`) | Implementada (básica) |
| 9 | Memoria | `aonix-memory` | Canónica, histórica y experimental; resto pendiente |
| 10 | Currículo | `aonix-curriculum` | Niveles 0–13 |
| 11 | Traducción humana | `aonix-trans-human` | Implementada |
| 12 | Traducción para IA | `aonix-trans-ai` | Implementada |
| 13 | Visualización 2D | `aonix-vis`, `aonix-viewer` | Implementada (Vulkan y HTML) |
| 14 | Experimentación y auditoría | — | Pendiente |
| 15 | Coordinador central | `aonix-coord` | Implementado |
| — | Optimizador (fase 6) | `aonix-opt` | Implementado (9 transformaciones) |
| — | Facade | `aonix` | Re-exporta todo; aloja los tests de integración |
| — | Interfaz | `aonix-cli` | Binario `aonix-cli` |

## Lo que queda fuera: la IA

AONIX no contiene ningún modelo ni dependencia de aprendizaje. La IA es otro
proyecto que arranca `aonix-cli serve` y habla el
[protocolo](../formatos/protocolo.md). `aonix-trans-ai` es la traducción (estado,
acciones, recompensa, registro), no una IA.

## Dependencias entre crates

Tomado de cada `Cargo.toml`:

| Crate | Depende de (workspace) | Dependencias externas |
|-------|------------------------|-----------------------|
| `aonix-core` | — | `blake3`, `toml`, `serde`, `thiserror` |
| `aonix-sim` | `aonix-core` | — |
| `aonix-validate` | `aonix-core` | `thiserror` |
| `aonix-eval` | `aonix-core` | — |
| `aonix-verify` | `aonix-core`, `aonix-sim` | `thiserror` |
| `aonix-memory` | `aonix-core`, `aonix-eval`, `aonix-verify` | `thiserror` |
| `aonix-opt` | `aonix-core`, `aonix-sim`, `aonix-verify`, `aonix-eval` | `thiserror` |
| `aonix-curriculum` | `aonix-core`, `aonix-sim`, `aonix-validate`, `aonix-verify`, `aonix-eval`, `aonix-memory`, `aonix-trans-human` | `serde`, `toml`, `thiserror` |
| `aonix-trans-human` | `aonix-core`, `aonix-sim`, `aonix-eval`, `aonix-verify`, `aonix-opt` | — |
| `aonix-trans-ai` | `aonix-core`, `aonix-sim`, `aonix-validate`, `aonix-verify`, `aonix-eval`, `aonix-trans-human` | `serde`, `toml`, `thiserror` |
| `aonix-coord` | `aonix-core`, `aonix-validate`, `aonix-verify`, `aonix-eval`, `aonix-opt`, `aonix-memory`, `aonix-curriculum`, `aonix-trans-ai` | `serde`, `serde_json`, `thiserror` |
| `aonix-vis` | `aonix-core`, `aonix-sim` | — |
| `aonix` (facade) | los 12 anteriores | — |
| `aonix-viewer` | `aonix` | `wgpu` (solo Vulkan), `winit` |
| `aonix-cli` | `aonix` | — |

```
aonix-core ◄── aonix-sim ◄── aonix-verify ◄── aonix-memory ──► aonix-eval
    ▲  ▲  ▲          ▲
    │  │  │          └──────────── aonix-opt ──► aonix-eval
    │  │  └── aonix-eval
    │  └───── aonix-validate
    └──────── (todos dependen de aonix-core)

aonix-curriculum ──► core, sim, validate, verify, eval, memory, trans-human
aonix-trans-human ──► core, sim, eval, verify, opt
aonix-trans-ai ──► core, sim, validate, verify, eval, trans-human
aonix-coord ──► core, validate, verify, eval, opt, memory, curriculum, trans-ai
```

Versiones de las dependencias externas: `[workspace.dependencies]` del
`Cargo.toml` raíz (`blake3 1.5`, `toml 0.8`, `serde 1.0`, `thiserror 1.0`).

## Flujo de datos

```
 .aoncir (texto)
     │ parse()                       valida TOML, versión, reglas C1/C2
     ▼
 Circuit (inmutable, sin meta)       CircuitBuilder::finish(): unicidad,
     │                               referencias, productores, grupos, DAG
     ├──► Netlist::new (compilado una vez)      (aonix-core)
     ├──► simulate / simulate_exhaustive        (aonix-sim, 64 vectores a la vez)
     ├──► verify / run_suite / certify          (aonix-verify)
     ├──► evaluate / compare                    (aonix-eval)
     ├──► optimize                              (aonix-opt)
     │         └──► Verified ──► MemoryStore::promote   (aonix-memory)
     └──► write / hash_canonical                (aonix-core)

 Agente ──► Action ──► BuildState::validate/apply ──► finalize() ──► Circuit
                       (aonix-validate)
```

## Reglas de dependencia (de docs/02) y cómo se cumplen hoy

| Regla | Estado |
|-------|--------|
| Las capas inferiores no dependen de las superiores | ✅ Impuesto por el grafo de crates |
| El simulador no depende del verificador | ✅ |
| El evaluador no decide, solo mide | ✅ `aonix-eval` solo devuelve métricas y órdenes |
| La visualización no escribe en memoria canónica | — (no existe aún) |
| La traducción para IA no genera acciones | — (no existe aún) |
| Solo el coordinador muta la memoria canónica, y solo a través del verificador | 🟡 `promote` exige un `Verified`; el coordinador aún no existe |

## Decisiones arquitectónicas transversales

- **Determinismo:** colecciones ordenadas (`BTreeMap`/`BTreeSet`), desempates
  por identificador, PRNG con semilla explícita (`SplitMix64`).
- **R2 por tipos:** `GateKind` es un enum cerrado de 3 variantes; todo `match`
  sobre él es exhaustivo.
- **Inmutabilidad:** un `Circuit` solo se crea con `CircuitBuilder::finish()` y
  no tiene métodos de mutación; los campos de `Gate` son privados.
