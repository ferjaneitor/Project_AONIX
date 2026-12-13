# Subsistemas

Una carpeta por capa funcional. Cada una contiene su `README.md` (qué es y
estado), sus documentos normativos `NN-*.md` y, si está implementada, un
`interno.md` con el funcionamiento actual del código.

| Subsistema | Capa | Crate | Estado | Norma |
|------------|------|-------|--------|-------|
| [Modelo de circuito](modelo-circuito/README.md) | 1 | `aonix-core` | ✅ Implementado | [01](../proyecto/01-reglas-absolutas.md), [02](../arquitectura/02-capas.md), [21](../formatos/aoncir/21-sintaxis.md) |
| [Validador de acciones](validador/README.md) | 4 | `aonix-validate` | ✅ Implementado | [08](validador/08-acciones-y-recompensas.md), [14](../arquitectura/14-rechazo.md) |
| [Simulador](simulador/README.md) | 5 | `aonix-sim` | ✅ Implementado (3 de 6 modos) | [02](../arquitectura/02-capas.md) |
| [Verificador](verificador/README.md) | 6 | `aonix-verify` | ✅ Implementado (exhaustivo) | [07](verificador/07-pruebas-y-verificacion.md), [13](../arquitectura/13-aceptacion.md) |
| [Evaluador](evaluador/README.md) | 7 | `aonix-eval` | ✅ Implementado | [02](../arquitectura/02-capas.md), [13](../arquitectura/13-aceptacion.md), [19](memoria/19-versionado.md) |
| [Pruebas escalables](pruebas/README.md) | 8 | `aonix-verify` | ✅ Implementado (básico) | [07](verificador/07-pruebas-y-verificacion.md), [22](pruebas/22-casos-limite.md) |
| [Memoria](memoria/README.md) | 9 | `aonix-memory` | 🟡 3 de 10 memorias | [05](memoria/05-sistema-de-memorias.md), [18](memoria/18-operativa-vs-no-operativa.md), [19](memoria/19-versionado.md) |
| [Currículo](curriculo/README.md) | 10 | `aonix-curriculum` | ✅ niveles 0–12; 13 en construcción | [06](curriculo/06-sistema-curricular.md), [12](curriculo/12-especificacion-de-tareas.md), [20](curriculo/20-catalogo-tareas-0-5.md) |
| [Traducción humana](traduccion-humana/README.md) | 11 | `aonix-trans-human` | ✅ | [02](../arquitectura/02-capas.md) |
| [Traducción para IA](traduccion-ia/README.md) | 12 | `aonix-trans-ai` | ✅ | [16](traduccion-ia/16-limites-de-visibilidad.md), [08](validador/08-acciones-y-recompensas.md) |
| [Visualización 2D](visualizacion/README.md) | 13 | `aonix-vis`, `aonix-viewer` | ✅ | [09](visualizacion/09-visualizacion-vulkan.md) |
| [Auditoría](auditoria/README.md) | 14 | — | ⬜ | [25](auditoria/25-auditoria-humana.md) |
| [Coordinador](coordinador/README.md) | 15 | `aonix-coord` | ✅ | [10](coordinador/10-coordinador.md) |
| [Computadora](computadora/README.md) | 13+ | `aonix-verify`, `aonix-coord` | 🟡 Entrega 1 en construcción | [diseño](../proyecto/diseno-computadora.md) |
| [Optimizador](optimizador/README.md) | Fase 6 | `aonix-opt` | ✅ Implementado (MVP) | [15](optimizador/15-reglas.md), [23](optimizador/23-transformaciones.md) |
| [CLI](cli/README.md) | Interfaz | `aonix-cli` | ✅ Implementada | — |

El formato `.aoncir` (capa 2) está en [formatos/aoncir](../formatos/aoncir/README.md).
