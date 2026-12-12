# Traducción humana — interno

Fase 8. La norma es [02 — Capas](../../arquitectura/02-capas.md), capa 11, y la
[hoja de ruta](../../proyecto/11-roadmap.md). Diseñado el 2026-12-12.

**Regla:** toda frase sale de la estructura o de la simulación; no se adivina.

## Qué explica

| Función (`aonix::explain`) | Responde a | Cómo |
|----------------------------|------------|------|
| `describe(circuit)` | Qué hace | Un párrafo: interfaz, qué calcula cada salida, compuertas, profundidad, camino más largo y señal más compartida |
| `behaviour(circuit, salida)` | Lo mismo, como dato | `Behaviour`, evaluable |
| `why(circuit, entrada, salida)` | Por qué vale eso | Cadena de causas hasta las entradas |
| `explain_failure(circuit, caso)` | Qué falló y dónde | Las causas de cada salida errónea y las compuertas que solo alimentan salidas erróneas |
| `explain_optimization(informe)` | Qué se optimizó | Cada transformación aceptada, compuertas antes y después, y la garantía |
| `explain_replacement(viejo, nuevo)` | Por qué se reemplazó | El primer criterio del ranking en el que difieren |

## Qué calcula una salida

1. Entradas que importan: las que cambian la salida en alguna fila.
2. Nombres reconocibles sobre ellas, en este orden: constante, copia o negación,
   AND/NAND, OR/NOR, paridad (XOR/XNOR), mayoría.
3. Si ninguno encaja, **suma de productos reducida** (Quine-McCluskey: primos,
   esenciales y después voraz). Es siempre correcta; no se promete mínima.
4. Con más de 12 entradas no se tabula: solo se dice de qué entradas depende
   (por el cono de la salida).

XOR o NAND aparecen aquí como **nombre de un comportamiento**, nunca como
compuerta.

## Por qué una salida vale lo que vale

Se recorre la compuerta que la produce y se citan los operandos que bastan para
fijar el resultado: ambos en `AND = 1` u `OR = 0`; el primero que decide en
`AND = 0` u `OR = 1`. Las entradas citadas son una razón suficiente: cambiando
cualquier otra, la salida no cambia. Un test lo comprueba sobre circuitos
aleatorios.

## Dónde se usa

- `aonix-cli explain <archivo> [bits]`.
- En el juego: `why <bits>` sobre el circuito a medias; al fallar una tarea, las
  causas del primer caso; al reemplazar la versión oficial, el motivo.

## Fuera de alcance

El significado de cada etiqueta semántica y la relación circuito-tarea (quedan
en la documentación). Los textos salen en inglés, como el resto de la CLI
(T-40).
