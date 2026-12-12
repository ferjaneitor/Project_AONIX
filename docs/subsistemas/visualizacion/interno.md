# Visualización — interno

Fase 11. Norma: [09](09-visualizacion-vulkan.md), sección «Modelo visual 2D
formal». Diseñado el 2026-12-12.

## Qué hay y qué falta

| | Estado |
|---|--------|
| Modelo visual (nodos, aristas, capas, conos, camino crítico, comparación) | ✅ |
| Visor HTML + SVG autocontenido | ✅ |
| Renderizador **Vulkan** y la meta de 60 FPS | ⬜ pendiente |

La norma fija el modelo visual como independiente del backend. El backend
(`ash`, `wgpu` o `vulkano`, P-01) sigue sin decidir y traería decenas de
dependencias: el visor HTML es un primer consumidor del mismo modelo, no un
sustituto de Vulkan.

## Piezas (`aonix-vis`)

| Función | Qué da |
|---------|--------|
| `layout(circuit)` | `VisualModel`: un nodo por compuerta y por puerto, una arista ortogonal por conexión, columnas por profundidad |
| `VisualModel::cone(salida)` | Nodos de los que depende una salida |
| `values(circuit, entrada)` | El valor de cada nodo, calculado por el simulador |
| `svg(modelo)` | El dibujo: formas clásicas de AND, OR y NOT; camino crítico y señales muertas marcados |
| `page(título, circuito)` | La página interactiva |
| `comparison_page(título, viejo, nuevo)` | Los dos circuitos, con las compuertas que desaparecen y las nuevas |

## Disposición

Determinista: la columna es la profundidad lógica; dentro de una columna, el
orden es el promedio de las posiciones de lo que alimenta cada nodo, y los
empates se rompen por nombre. Las salidas van en la última columna.

## El visor no calcula

La página **no simula**: lleva ya calculados por `aonix-sim` los valores de cada
nodo para cada entrada (hasta 10 entradas; con más, para las entradas todo-cero,
todo-uno, un solo uno y un solo cero). En el navegador solo se mira: elegir la
entrada, animar por niveles, resaltar un cono, acercar y desplazar.

## Uso

```powershell
cargo run -q -p aonix-cli -- view crates/aonix/tests/data/one_bit_full_adder.aoncir sumador.html
```
