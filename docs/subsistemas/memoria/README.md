# Memoria (capa 9)

**Crate:** `aonix-memory` (`crates/aonix-memory/src/`), re-exportado como `aonix::memory`.
**Estado:** 3 de las 10 memorias normativas (Fase 4).
**Funcionamiento interno:** [interno.md](interno.md).

## Qué es

Persistencia técnica. Guarda la **versión oficial activa** de cada circuito,
conserva todas las anteriores (histórico append-only) y aparta los candidatos
rechazados (experimental). La memoria nunca puede servir de atajo para violar
las reglas absolutas.

## Norma aplicable

| Documento | Contenido |
|-----------|-----------|
| [05 — Sistema de memorias](05-sistema-de-memorias.md) | Las 10 memorias, flujos durante un episodio, reglas inviolables |
| [18 — Operativa vs no operativa](18-operativa-vs-no-operativa.md) | Qué memoria puede influir en decisiones y cuál no |
| [19 — Versionado](19-versionado.md) | Oficial activo vs histórica, criterio de reemplazo, empates |

## Norma vs realidad

| Memoria (docs/05) | Estado |
|-------------------|--------|
| 1. Canónica (oficial activo) | ✅ `active.aoncir` |
| 2. Histórica de versiones | ✅ `history/<hash>.aoncir` |
| 4. Experimental | ✅ `experimental/<hash>.aoncir` |
| 3. Aprendizaje, 5. Pruebas, 6. Visual, 7. Curricular, 8. Trayectorias, 9. Fallos, 10. Optimización | ⬜ |

| Regla | Estado |
|-------|--------|
| Una sola versión oficial activa por (circuito, parámetros) | ✅ |
| Las anteriores no se borran | ✅ |
| Reemplazo solo por mejora estricta; empate gana el titular | ✅ |
| Promoción atómica | ✅ con bloqueo por clave, `fsync` y `rename` |
| El mismo circuito con otros nombres no se guarda dos veces | ✅ |
| Solo se promueve lo verificado, con la misma interfaz y función | ✅ |
| Se conservan los metadatos (`predecessor`, `status`…) | ✅ |
| El oficial activo no tiene señales muertas | ✅ |
