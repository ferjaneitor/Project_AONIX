# Documentación de AONIX

Índice maestro. Toda la documentación del proyecto vive aquí, organizada por
áreas. Cada carpeta tiene su propio `README.md` con su índice y su estado.

## Mapa

```
docs/
├── README.md                  ← este índice
├── proyecto/                  qué es AONIX, reglas, glosario, roadmap, progreso, decisiones
├── arquitectura/              capas, crates, dependencias, flujo de datos, aceptación y rechazo
├── formatos/
│   ├── aoncir/                formato canónico del circuito (norma + implementación)
│   └── aonclg/                formato de aprendizaje para IA (solo norma)
├── subsistemas/               una carpeta por capa: norma, estado y funcionamiento interno
│   ├── modelo-circuito/       capa 1   · aonix-core
│   ├── validador/             capa 4   · aonix-validate
│   ├── simulador/             capa 5   · aonix-sim
│   ├── verificador/           capa 6   · aonix-verify
│   ├── evaluador/             capa 7   · aonix-eval
│   ├── pruebas/               capa 8   · aonix-verify
│   ├── memoria/               capa 9   · aonix-memory
│   ├── curriculo/             capa 10  · (sin implementar)
│   ├── traduccion-humana/     capa 11  · (sin implementar)
│   ├── traduccion-ia/         capa 12  · (sin implementar)
│   ├── visualizacion/         capa 13  · (sin implementar)
│   ├── auditoria/             capa 14  · (sin implementar)
│   ├── coordinador/           capa 15  · (sin implementar)
│   ├── optimizador/           fase 6   · aonix-opt
│   └── cli/                   interfaz · aonix-cli
├── desarrollo/                compilar, probar, fixtures, convenciones de código
└── revision/                  revisiones estructurales fechadas
```

## Dónde empezar

| Si quieres… | Lee |
|-------------|-----|
| Entender qué es AONIX | [proyecto/00-vision.md](proyecto/00-vision.md) y [proyecto/01-reglas-absolutas.md](proyecto/01-reglas-absolutas.md) |
| Saber en qué punto está el desarrollo | [proyecto/progreso.md](proyecto/progreso.md) |
| Ver cómo encajan las piezas | [arquitectura/README.md](arquitectura/README.md) |
| Saber cómo funciona un crate por dentro | `subsistemas/<parte>/interno.md` |
| Compilar, probar, añadir un fixture | [desarrollo/README.md](desarrollo/README.md) |
| Ver los problemas conocidos y el plan de arreglo | [revision/2026-12/00-README.md](revision/2026-12/00-README.md) |

## Tipos de documento

Cada carpeta de subsistema usa los mismos nombres:

| Archivo | Contenido |
|---------|-----------|
| `README.md` | Qué es, en qué capa está, qué crate lo implementa, estado, enlaces |
| `NN-*.md` | **Norma**: cómo debe comportarse (documentos normativos numerados) |
| `interno.md` | **Implementación actual**: tipos, algoritmos, invariantes, errores, tests y límites conocidos |

Si la norma y `interno.md` no coinciden, la diferencia está registrada en
[revision/2026-12/02-hallazgos.md](revision/2026-12/02-hallazgos.md).

## Documentos normativos por número

Los números `NN` son **identificadores estables**: el código y otros documentos
citan `docs/NN` (por ejemplo `docs/21 §C1`). Al reorganizar carpetas el número
no cambia.

| NN | Documento | Ubicación |
|----|-----------|-----------|
| 00 | Visión y principio rector | [proyecto/00-vision.md](proyecto/00-vision.md) |
| 01 | Reglas absolutas | [proyecto/01-reglas-absolutas.md](proyecto/01-reglas-absolutas.md) |
| 02 | Arquitectura por capas | [arquitectura/02-capas.md](arquitectura/02-capas.md) |
| 03 | Formato `.aoncir` | [formatos/aoncir/03-especificacion.md](formatos/aoncir/03-especificacion.md) |
| 04 | Formato `.aonclg` | [formatos/aonclg/04-especificacion.md](formatos/aonclg/04-especificacion.md) |
| 05 | Sistema de memorias | [subsistemas/memoria/05-sistema-de-memorias.md](subsistemas/memoria/05-sistema-de-memorias.md) |
| 06 | Sistema curricular | [subsistemas/curriculo/06-sistema-curricular.md](subsistemas/curriculo/06-sistema-curricular.md) |
| 07 | Pruebas y verificación | [subsistemas/verificador/07-pruebas-y-verificacion.md](subsistemas/verificador/07-pruebas-y-verificacion.md) |
| 08 | Acciones y recompensas | [subsistemas/validador/08-acciones-y-recompensas.md](subsistemas/validador/08-acciones-y-recompensas.md) |
| 09 | Visualización 2D con Vulkan | [subsistemas/visualizacion/09-visualizacion-vulkan.md](subsistemas/visualizacion/09-visualizacion-vulkan.md) |
| 10 | Coordinador central | [subsistemas/coordinador/10-coordinador.md](subsistemas/coordinador/10-coordinador.md) |
| 11 | Hoja de ruta | [proyecto/11-roadmap.md](proyecto/11-roadmap.md) |
| 12 | Especificación de tareas | [subsistemas/curriculo/12-especificacion-de-tareas.md](subsistemas/curriculo/12-especificacion-de-tareas.md) |
| 13 | Aceptación de un circuito | [arquitectura/13-aceptacion.md](arquitectura/13-aceptacion.md) |
| 14 | Rechazo | [arquitectura/14-rechazo.md](arquitectura/14-rechazo.md) |
| 15 | Reglas de optimización | [subsistemas/optimizador/15-reglas.md](subsistemas/optimizador/15-reglas.md) |
| 16 | Límites de visibilidad para la IA | [subsistemas/traduccion-ia/16-limites-de-visibilidad.md](subsistemas/traduccion-ia/16-limites-de-visibilidad.md) |
| 17 | Relación `.aoncir` ↔ `.aonclg` | [formatos/aonclg/17-relacion-con-aoncir.md](formatos/aonclg/17-relacion-con-aoncir.md) |
| 18 | Memoria operativa vs no operativa | [subsistemas/memoria/18-operativa-vs-no-operativa.md](subsistemas/memoria/18-operativa-vs-no-operativa.md) |
| 19 | Política de versionado | [subsistemas/memoria/19-versionado.md](subsistemas/memoria/19-versionado.md) |
| 20 | Catálogo de tareas niveles 0–5 | [subsistemas/curriculo/20-catalogo-tareas-0-5.md](subsistemas/curriculo/20-catalogo-tareas-0-5.md) |
| 21 | Sintaxis de `.aoncir` | [formatos/aoncir/21-sintaxis.md](formatos/aoncir/21-sintaxis.md) |
| 22 | Catálogo de casos límite | [subsistemas/pruebas/22-casos-limite.md](subsistemas/pruebas/22-casos-limite.md) |
| 23 | Transformaciones del optimizador | [subsistemas/optimizador/23-transformaciones.md](subsistemas/optimizador/23-transformaciones.md) |
| 24 | Etiquetas semánticas | [formatos/aoncir/24-etiquetas-semanticas.md](formatos/aoncir/24-etiquetas-semanticas.md) |
| 25 | Auditoría humana | [subsistemas/auditoria/25-auditoria-humana.md](subsistemas/auditoria/25-auditoria-humana.md) |
| — | Glosario | [proyecto/glosario.md](proyecto/glosario.md) |
| — | Progreso | [proyecto/progreso.md](proyecto/progreso.md) |

## Reglas de mantenimiento

1. Toda modificación relevante del código añade una entrada en
   [proyecto/progreso.md](proyecto/progreso.md).
2. Si un cambio altera el funcionamiento de un crate, se actualiza el
   `interno.md` de su subsistema en el mismo commit.
3. Un documento nuevo se coloca en la carpeta de su área y se enlaza desde el
   `README.md` de esa carpeta y, si es normativo, desde la tabla de arriba con
   el siguiente número libre (26, 27, …).
4. Los documentos normativos se escriben en español; los comentarios de código,
   en inglés (convención actual).
