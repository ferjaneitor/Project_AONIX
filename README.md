# AONIX

**AND-OR-NOT Integrated eXploration**

AONIX es una plataforma determinista, 2D, escalable, verificable y visual donde agentes humanos, buscadores automáticos y modelos de IA aprenden a construir, simular, verificar, optimizar, visualizar y explicar circuitos digitales usando exclusivamente las compuertas primitivas **AND**, **OR** y **NOT**.

> La IA propone, pero AONIX determina la verdad técnica.

AONIX no es la IA. AONIX es el mundo formal donde la IA aprende.

La IA es **otro proyecto**: aquí no hay ningún modelo. Se conecta con `aonix-cli serve` y el [protocolo](docs/formatos/protocolo.md).

---

## Reglas absolutas

1. El sistema es un entorno lógico y visual **2D**.
2. Las únicas compuertas primitivas son **AND, OR y NOT**.

No existen como primitivas: XOR, XNOR, NAND, NOR, ni ninguna otra derivada. Los circuitos compuestos (multiplexores, full adders, ALUs, registros, CPUs mínimas) **sí** pueden guardarse como entidades canónicas, siempre que estén expandidos internamente a AND/OR/NOT.

Detalle exhaustivo: [docs/proyecto/01-reglas-absolutas.md](docs/proyecto/01-reglas-absolutas.md).

---

## Mapa de capas

| # | Capa | Responsabilidad |
|---|------|-----------------|
| 1 | Mundo lógico | Señales, compuertas, circuitos, estados, tareas, pruebas, niveles |
| 2 | `.aoncir` | Representación canónica del circuito |
| 3 | `.aonclg` | Representación de aprendizaje para IA |
| 4 | Validador | Revisa si una acción es legal antes de ejecutarla |
| 5 | Simulador | Ejecuta circuitos sobre entradas |
| 6 | Verificador | Decide si el circuito cumple su especificación |
| 7 | Evaluador | Mide calidad estructural |
| 8 | Pruebas escalables | Exhaustivas, aleatorias, dirigidas, por propiedades, modulares |
| 9 | Memoria | Canónica, histórica, aprendizaje, experimental, pruebas, visual, curricular, trayectorias, fallos, optimización |
| 10 | Currículo | Niveles y condiciones de avance |
| 11 | Traducción humana | Explica circuitos, errores, métricas, decisiones |
| 12 | Traducción para IA | Estado, acciones, recompensas, contexto |
| 13 | Visualización 2D (Vulkan) | Renderiza grafos, señales, conos, flujos |
| 14 | Experimentación y auditoría | Intentos, regresiones, benchmarks, trazabilidad |
| 15 | Coordinador central | Orquesta todos los módulos por episodio |

Detalle por capa: [docs/arquitectura/02-capas.md](docs/arquitectura/02-capas.md).

---

## Documentación

Toda la documentación está en [`docs/`](docs/README.md), organizada por áreas:

| Carpeta | Contenido |
|---------|-----------|
| [proyecto/](docs/proyecto/README.md) | Visión, reglas absolutas, glosario, hoja de ruta, progreso, decisiones |
| [arquitectura/](docs/arquitectura/README.md) | Capas, crates, dependencias, aceptación y rechazo |
| [formatos/](docs/formatos/README.md) | `.aoncir` y `.aonclg` |
| [subsistemas/](docs/subsistemas/README.md) | Una carpeta por capa: norma, estado y funcionamiento interno |
| [desarrollo/](docs/desarrollo/README.md) | Compilar, probar, fixtures, convenciones |
| [revision/](docs/revision/README.md) | Revisiones estructurales fechadas |

Punto de entrada: [docs/README.md](docs/README.md). Estado del desarrollo: [docs/proyecto/progreso.md](docs/proyecto/progreso.md).

---

## Estado

**Fases 1–13 implementadas**, las seis primeras re-certificadas con sumadores de 4 y 8 bits, tras una revisión estructural (30 hallazgos, los críticos resueltos; ver [docs/revision/2026-12](docs/revision/2026-12/00-README.md)). La Fase 7 añade los niveles 0–5 jugables (`cargo run -p aonix-cli -- play <agente>`); la Fase 8 las explica (`aonix-cli explain`) y la 9 ofrece a una IA estado, acciones legales, recompensa y registro `.aonclg`; la 10 los une en un coordinador (`aonix-cli run`); la 11 los dibuja (visor Vulkan `aonix-viewer`); la 12 añade los niveles 6–10, hasta la ALU, y la 13 el tiempo: latches, registros, memoria y las piezas de una CPU. Desde el nivel 13 la IA diseña **una computadora entera** con compuertas (instrucciones, procesador, memoria, reloj, cargador y programas), cada compuerta tarda 1 unidad, y AONIX la verifica con entradas nuevas en cada entrega y la premia frente a una referencia humana en tamaño, tiempo y energía (`aonix-cli submit`; [diseño](docs/proyecto/diseno-computadora.md)). Los agentes juegan también las tareas con memoria, y el visor traza caminos y reproduce un intento (`aonix-viewer <intento.aonclg>`). Implementados el modelo de circuito, el parser/writer `.aoncir`, la validación documental, el simulador determinista (vector único, por lotes y tabla de verdad exhaustiva), el **hash canónico** `blake3:`, una **CLI**, el **validador de acciones**, el **verificador exhaustivo** (decisión PASA/FALLA), el **evaluador estructural** (métricas + ranking determinista), la **memoria canónica/histórica** (promoción atómica, dedupe, histórico append-only), las **pruebas escalables** (exhaustiva/aleatoria con semilla/casos límite/regresión) y el **optimizador estructural** (transformaciones que preservan comportamiento, comprobadas por equivalencia contra el original). El código está organizado como **workspace multi-crate** (`aonix-core`, `aonix-sim`, `aonix-validate`, `aonix-verify`, `aonix-eval`, `aonix-memory`, `aonix-opt`, `aonix-curriculum`, `aonix-trans-human`, `aonix-trans-ai`, `aonix-coord`, `aonix-vis`, `aonix-viewer`, `aonix-reference`, `aonix`, `aonix-cli`).

El registro de avance vivo está en [docs/proyecto/progreso.md](docs/proyecto/progreso.md); las fases siguientes, en [docs/proyecto/11-roadmap.md](docs/proyecto/11-roadmap.md).

Verificación (con `rustc 1.89`): `cargo test --workspace` (451 tests en verde, más 9 marcados como ignorados: mediciones de rendimiento, regeneraciones y el test de GPU), `cargo clippy --workspace --all-targets -- -D warnings` y `cargo doc`, sin warnings.

## Stack

- **Lenguaje:** Rust edición 2024
- **Visualización:** Vulkan (capa puramente de render; no decide, no verifica)
- **Formatos propios:** `.aoncir`, `.aonclg`
- **Determinismo:** misma entrada + mismo circuito → mismo resultado, siempre

## Licencia

Por definir.
