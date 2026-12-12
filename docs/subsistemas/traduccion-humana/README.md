# Traducción humana (capa 11)

**Crate previsto:** `aonix-trans-human`.
**Estado:** sin implementar (**Fase 8**).

## Qué es

Explica al humano qué hace un circuito y qué ha pasado, **derivado siempre de la
estructura real**, nunca de especulación: qué calcula, por qué una salida se
activa con una entrada, qué prueba falló y qué región la causa, qué optimización
se aplicó, por qué una versión reemplazó a otra, qué falta para avanzar de
nivel.

## Norma

No tiene documento propio. Su responsabilidad está en
[02 — Capas](../../arquitectura/02-capas.md), capa 11, y sus entregables en
[11 — Hoja de ruta](../../proyecto/11-roadmap.md), Fase 8.

**Criterio de aceptación:** para cualquier `.aoncir` válido, genera un párrafo
legible que describe correctamente su comportamiento.

## Insumos que ya existen

| Explicación | Dato de origen |
|-------------|----------------|
| Qué hace | `simulate_exhaustive` (tabla de verdad) |
| Por qué falló | `VerificationReport.failing_cases` |
| Qué se optimizó | `OptReport.log` |
| Por qué hubo reemplazo | `PromotionOutcome` + `Metrics` + `compare` |

Faltan: trazas de propagación (modo de simulación "para visualización") y
análisis de conos lógicos.
