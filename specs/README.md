# Specs de `sistema`

Cada archivo es una sola funcionalidad de MurtaOS, con sus pruebas.

| Spec | Archivo | Depende de |
| --- | --- | --- |
| 4.02 | [4.02-version.md](4.02-version.md) | nada |
| 4.01 | [4.01-ficha.md](4.01-ficha.md) | 4.02 |
| 4.03 | [4.03-lista.md](4.03-lista.md) | 4.02 |
| 3.02 | [3.02-avisos-bateria.md](3.02-avisos-bateria.md) | nada |
| 3.06 | [3.06-registro.md](3.06-registro.md) | nada |
| 5.06 | [5.06-reconexion.md](5.06-reconexion.md) | nada |
| 5.08 | [5.08-guia-robo.md](5.08-guia-robo.md) | nada |
| 5.03 | [5.03-hora.md](5.03-hora.md) | nada |
| 5.01 | [5.01-estado-red.md](5.01-estado-red.md) | nada |
| 3.03 | [3.03-brillo.md](3.03-brillo.md) | nada |

## Al escribir un spec nuevo

Salió de probar los primeros cuatro con Haiku.

- Decir en qué orden se revisan los errores.
- Poner un tope a los números y tamaños que llegan de afuera.
- Validar todo nombre o ruta que después se use en el disco.
- Decir qué hacer con lo que falta, lo vacío y el código de ejemplo de `cargo new`.
- Probar el spec con una solución propia antes de entregarlo.
- Fijar la versión de Rust: la de Buildroot es la 1.82.
