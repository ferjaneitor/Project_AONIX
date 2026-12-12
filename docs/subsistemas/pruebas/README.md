# Pruebas escalables (capa 8)

**Código:** módulos `generators` y `suite` de `aonix-verify` (antes el crate
`aonix-test`; D-4), re-exportados como `aonix::testing`.
**Estado:** implementado en versión básica (Fase 5).
**Funcionamiento interno:** [interno.md](interno.md).

## Qué es

Elige **qué entradas** probar (exhaustivas, aleatorias con semilla, casos
límite, regresión) y se las pasa al verificador, que decide. "El runner elige;
el verificador decide."

## Norma aplicable

| Documento | Contenido |
|-----------|-----------|
| [07 — Pruebas y verificación](../verificador/07-pruebas-y-verificacion.md) | Matriz normativa de pruebas por nivel, umbrales de cobertura aleatoria, estrategias de selección |
| [22 — Casos límite](22-casos-limite.md) | Catálogo de casos límite por familia de circuitos |

## Norma vs realidad

| Requisito | Estado |
|-----------|--------|
| Exhaustiva para lógica pequeña | ✅ (≤ 20 entradas) |
| Aleatoria reproducible con semilla | ✅ `SplitMix64` |
| Casos límite genéricos (todo-0, todo-1, un bit, alternados) | ✅ |
| Casos límite **por familia** (docs/22) | ⬜ |
| Regresión que reaparece en futuras ejecuciones | 🟡 solo dentro del mismo proceso; no se persiste |
| Exhaustiva **y** aleatoria combinadas | 🟡 la aleatoria solo se usa si la exhaustiva no es posible |
| Matriz por nivel (docs/07) | ⬜ necesita el currículo |

Se fusionó en `aonix-verify` en la Etapa 4.
