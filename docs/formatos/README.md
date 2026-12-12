# Formatos

AONIX tiene dos formatos propios, con roles separados:

| Formato | Rol | Estado | Carpeta |
|---------|-----|--------|---------|
| `.aoncir` | **Verdad técnica**: el circuito canónico (puertos, señales, compuertas, grupos) | Implementado, versión `1.0.0` (TOML) | [aoncir/](aoncir/README.md) |
| `.aonclg` | **Contexto de aprendizaje** para IA (trayectorias, intentos, razonamiento) | Solo norma | [aonclg/](aonclg/README.md) |

Y un contrato con el exterior: el [protocolo AONIX ↔ IA](protocolo.md), JSON
por líneas, para la IA que vive en otro proyecto.

Regla central ([docs/17](aonclg/17-relacion-con-aoncir.md)): todo `.aonclg`
referencia un `.aoncir` existente; un `.aonclg` nunca altera la verdad técnica.
