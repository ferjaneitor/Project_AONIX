# Verificador (capa 6)

**Crate:** `aonix-verify` (`crates/aonix-verify/src/`), re-exportado como `aonix::verify`.
**Estado:** implementado (Fase 2, ampliado en Fase 5).
**Funcionamiento interno:** [interno.md](interno.md).

## Qué es

La **única** fuente de la decisión "correcto / incorrecto": compara lo que
produce un circuito con lo que exige una especificación y devuelve **PASA** o
**FALLA**, con los casos fallidos concretos.

## Norma aplicable

| Documento | Contenido |
|-----------|-----------|
| [07 — Pruebas y verificación](07-pruebas-y-verificacion.md) | Diferencia entre validar, probar y verificar; matriz de pruebas por nivel; composición de la decisión final |
| [13 — Aceptación](../../arquitectura/13-aceptacion.md), puerta 2 | Corrección funcional como requisito de aceptación |
| [14 — Rechazo](../../arquitectura/14-rechazo.md), nivel L1 | Rechazo por verificador |

Las suites de prueba (capa 8) están en [pruebas/](../pruebas/README.md).

## Norma vs realidad

| Estrategia de docs/02 y docs/07 | Estado |
|---------------------------------|--------|
| Exhaustiva (≤ 20 entradas) | ✅ |
| Comparación contra modelo de referencia | ✅ circuito de referencia (`.aoncir`) o función Rust; las funciones aún no tienen id de catálogo — H-09 |
| Aleatoria con semilla, casos límite, regresión | ✅ módulos `generators` y `suite` |
| Por propiedades, modular, incremental, por señal semántica | ⬜ |
| `TruthTable` con `coverage: complete \| partial` (docs/12) | ✅ |
| `ReferenceCircuit` (docs/12) | ✅ guarda el circuito, no su hash |
| `PropertyList`, `TemporalSpec` (docs/12) | ⬜ |
| Solo lo verificado puede promoverse | ✅ la memoria exige `Verified` |

## API pública

| Elemento | Rol |
|----------|-----|
| `Specification` | `TruthTable`, `ReferenceFunction` o `ReferenceCircuit` |
| `TruthTable`, `ReferenceFunction`, `Coverage`, `SpecError` | Construcción de especificaciones |
| `certify(documento, &Specification) -> Verified` | Prueba de verificación completa; la única que acepta la memoria |
| `verify(&Circuit, &Specification)` | Verificación completa |
| `verify_inputs(&Circuit, &Specification, &[Vec<bool>])` | Verificación sobre entradas elegidas (la usan las suites) |
| `VerificationReport`, `Decision`, `FailingCase`, `VerifyError` | Resultado |
