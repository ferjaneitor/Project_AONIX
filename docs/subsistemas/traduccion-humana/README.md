# Traducción humana (capa 11)

**Crate:** `aonix-trans-human`.
**Estado:** implementada (Fase 8).
**Cómo funciona:** [interno.md](interno.md).

```powershell
cargo run -q -p aonix-cli -- explain crates/aonix/tests/data/one_bit_full_adder.aoncir
```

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

