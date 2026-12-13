# Proyecto

Qué es AONIX, sus reglas inviolables, su vocabulario, su plan y su estado.

| Documento | Contenido |
|-----------|-----------|
| [00 — Visión](00-vision.md) | Definición, principio rector ("la IA propone, AONIX determina la verdad técnica"), reparto de roles, objetivos y lo que AONIX no es |
| [01 — Reglas absolutas](01-reglas-absolutas.md) | R1 (mundo 2D) y R2 (solo AND, OR, NOT); diferencia entre primitiva, derivada y circuito compuesto guardable |
| [Glosario](glosario.md) | Vocabulario normativo |
| [11 — Hoja de ruta](11-roadmap.md) | Fases 0–14 con entregables y criterios de aceptación |
| [Progreso](progreso.md) | Bitácora viva de implementación: qué está hecho, verificado y qué sigue. **Léelo primero en cada sesión** |
| [Decisiones](decisiones.md) | Registro de decisiones tomadas y pendientes |
| [Diseño — una computadora desde cero](diseno-computadora.md) | Niveles 13 en adelante: la IA diseña su computadora entera; física, problemas, premio frente a referencias humanas. Aprobado el 2026-12-12; [plan de la entrega 1](plan-computadora-entrega-1.md) |

## Resumen en una página

- **Qué es:** un mundo formal, determinista y verificable donde humanos,
  buscadores y modelos de IA construyen circuitos digitales usando solo AND, OR
  y NOT.
- **Qué no es:** una IA, una biblioteca de compuertas, una herramienta CAD.
- **Regla de oro:** ningún agente declara que algo es correcto; lo deciden los
  módulos deterministas (validador, simulador, verificador, evaluador, memoria,
  coordinador).
- **Stack:** Rust 2024, workspace de 16 crates, formatos propios `.aoncir`
  (implementado) y `.aonclg` (implementado), visor Vulkan.
- **Estado (2026-12-11):** fases 1–13 implementadas, tras la
  [revisión estructural](../revision/2026-12/00-README.md); sigue la Fase 14.
