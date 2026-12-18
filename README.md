# T&M Notes

Una aplicación sencilla de escritorio, hecha con Rust, para crear y editar notas en texto normal y Markdown.

> **Estado:** proyecto en etapa inicial. Esta página describe el propósito y las funciones previstas.

## Objetivos

- Ofrecer una interfaz simple y cómoda para escribir notas.
- Crear y editar archivos de texto plano (`.txt`) y Markdown (`.md`).
- Incorporar el formato comprimido `.mdfz` para guardar documentos Markdown ocupando menos espacio.
- Mantener el contenido fácil de recuperar y editar desde la aplicación.

## Formatos

| Extensión | Uso |
| --- | --- |
| `.txt` | Texto plano. |
| `.md` | Documento Markdown sin comprimir. |
| `.mdfz` | Documento Markdown en el formato comprimido propio de T&M Notes. |

La especificación binaria y el algoritmo de compresión de `.mdfz` se definirán durante la implementación. El formato está pensado para almacenar Markdown comprimido, no como un formato de cifrado.

## Tecnología

- **Rust** para la aplicación y su lógica.
- Interfaz gráfica sencilla, por definir.

## Desarrollo

El repositorio está comenzando. La implementación de la aplicación, la interfaz y la especificación de `.mdfz` todavía están pendientes.
