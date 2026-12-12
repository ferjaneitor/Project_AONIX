# Experimentación y auditoría (capa 14)

**Crate previsto:** `aonix-audit`.
**Estado:** sin implementar. No tiene fase propia en el roadmap; se reparte
entre las Fases 10 (coordinador) y 14 (robustecimiento).

## Qué es

Trazabilidad completa: intentos y resultados, benchmarks, comparaciones entre
versiones, regresiones detectadas, optimizaciones aplicadas y revertidas,
decisiones del coordinador. Incluye la política de **auditoría humana**: qué
cambios requieren revisión de una persona y con qué severidad.

## Norma

| Documento | Contenido |
|-----------|-----------|
| [25 — Auditoría humana](25-auditoria-humana.md) | Severidades (S0 = no auditable: las invariantes no se negocian), qué cambios requieren auditoría, registro |
| [02 — Capas](../../arquitectura/02-capas.md), capa 14 | Qué se guarda |

## Lo que ya deja rastro hoy

| Rastro | Dónde |
|--------|-------|
| Versiones reemplazadas | `history/` de la [memoria](../memoria/README.md) |
| Candidatos rechazados | `experimental/` de la memoria |
| Pasos del optimizador (aceptados y rechazados) | `OptReport.log`, solo en memoria del proceso |
| Historial del desarrollo | [progreso](../../proyecto/progreso.md) y git |
