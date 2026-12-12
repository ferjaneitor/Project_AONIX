# Modelo de circuito (capa 1 — mundo lógico)

**Crate:** `aonix-core`, módulo `circuit_model` (`crates/aonix-core/src/circuit_model/`).
**Estado:** implementado (Fase 1).
**Funcionamiento interno:** [interno.md](interno.md).

## Qué es

Los tipos fundamentales del universo AONIX: valores lógicos, puertos, señales,
compuertas primitivas, grupos semánticos y el circuito inmutable. No simula, no
valida acciones, no dibuja: solo define estructuras y sus invariantes.

## Norma aplicable

- [01 — Reglas absolutas](../../proyecto/01-reglas-absolutas.md): R2 (solo AND, OR, NOT).
- [02 — Capas](../../arquitectura/02-capas.md), capa 1.
- [21 — Sintaxis `.aoncir`](../../formatos/aoncir/21-sintaxis.md): reglas del grafo.
- [24 — Etiquetas semánticas](../../formatos/aoncir/24-etiquetas-semanticas.md).

## API pública (re-exportada en `aonix::circuit_model`)

| Tipo | Rol |
|------|-----|
| `Circuit` | Circuito inmutable, listo para simular, medir, escribir o hashear |
| `CircuitBuilder` | Única forma de crear un `Circuit` |
| `Gate`, `GateKind`, `GateIdentifier`, `SignalReference` | Compuertas y sus entradas |
| `Port`, `PortRole`, `PortIdentifier`, `GroupIdentifier`, `SemanticTag` | Puertos y etiquetas |
| `Signal`, `SignalIdentifier` | Señales internas |
| `SemanticGroup`, `SemanticGroupKind`, `SemanticGroupIdentifier`, `SemanticGroupMember` | Grupos (buses, flags…) |
| `Bit`, `InputVector`, `OutputVector` | Valores lógicos |
| `AonixError`, `AonixResult` | Errores del núcleo |

Los tipos `Task`, `Spec`, `Level`, `EpisodeState` que lista docs/02 para esta
capa **no están aquí**: `Specification` vive en `aonix-verify` y el resto no
existe todavía.

## Problemas conocidos

H-02, H-03, H-04 y H-07 se resolvieron en la Etapa 1. Quedan H-14 (recursión en
evaluador y validador) y H-23 en el formato, en
[revision/2026-12/02-hallazgos.md](../../revision/2026-12/02-hallazgos.md).
