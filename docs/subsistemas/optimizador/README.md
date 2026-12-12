# Optimizador estructural (Fase 6)

**Crate:** `aonix-opt` (`crates/aonix-opt/src/`), re-exportado como `aonix::opt`.
**Estado:** implementado como MVP (4 de las transformaciones del catálogo).
**Funcionamiento interno:** [interno.md](interno.md).

## Qué es

Reduce un circuito aplicando transformaciones que **preservan el
comportamiento**. Cada paso se re-verifica contra el circuito original y solo
se acepta si mejora estrictamente según el evaluador. Nunca introduce
compuertas distintas de AND/OR/NOT.

## Norma aplicable

| Documento | Contenido |
|-----------|-----------|
| [15 — Reglas de optimización](15-reglas.md) | Qué se optimiza, transformaciones legítimas y prohibidas, garantía de preservación, pipeline, memoria de optimización |
| [23 — Transformaciones](23-transformaciones.md) | Catálogo cerrado con identificadores (A.1, A.3, B.1, E.1…) |

## Norma vs realidad

| Requisito | Estado |
|-----------|--------|
| Eliminar señales muertas (A.1) | ✅ |
| Doble negación (A.3) | ✅ |
| Idempotencia (B.1) | ✅ |
| Subexpresiones comunes (E.1) | ✅ |
| De Morgan, absorción, reasociación, reducción de profundidad, resto del catálogo | ⬜ |
| Iteración a punto fijo | ✅ |
| Re-verificación en cada paso | ✅ exhaustiva ≤ 20 entradas; muestreo por encima — H-10 |
| Registro de transformaciones | ✅ en memoria (`OptReport.log`); no se persiste |
| Conservar grupos semánticos | ✅ |
| Conservar etiquetas de señales sin grupo (docs/24 §U.3) | 🟡 |
