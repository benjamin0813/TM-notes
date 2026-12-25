# Contribuir a T&M Notes

Gracias por ayudar a mejorar T&M Notes. Para cambios grandes, abre primero un issue para conversar sobre el alcance y evitar trabajo duplicado. Para errores, usa la plantilla de informe e incluye pasos reproducibles, versión de la app y sistema operativo.

## Preparar el entorno

Necesitas Rust estable y Cargo. En Linux instala las bibliotecas de desarrollo indicadas en [README.md](README.md#requisitos).

## Comprobar los cambios

Desde la raíz del proyecto, ejecuta:

```sh
cargo fmt --all -- --check
cargo test --release --locked
cargo clippy --all-targets --all-features --release --locked -- -D warnings
```

## Pull requests

- Dirige la propuesta a `main` y explica el problema, el cambio y cómo lo verificaste.
- Mantén los cambios centrados y añade pruebas cuando corresponda.
- No incluyas ejecutables, instaladores, archivos de `target/` ni cuadernos de ejemplo con contenido personal.
- No incluyas contraseñas, tokens, claves, datos reales de notas ni otros secretos en issues, commits o capturas.
