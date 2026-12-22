# Revisión de T&M Notes 0.2.0

## Pasadas de comprobación

### 1. Compilación y comportamiento de archivos
- [`src/document.rs:240`](../src/document.rs#L240) y [`src/document.rs:271`](../src/document.rs#L271) conservan BOM y finales CRLF al guardar texto. La lectura comunica errores de codificación y limita el tamaño. Prueba en [la línea 352](../src/document.rs#L352).
- [`src/app.rs:327`](../src/app.rs#L327) y [`src/app.rs:435`](../src/app.rs#L435) avisan si el archivo cambió desde su apertura o guardado. La comparación usa tamaño y fecha de modificación. Prueba de cambios de tamaño en [la línea 908](../src/app.rs#L908).
- [`src/app/widgets.rs:95`](../src/app/widgets.rs#L95) simplifica los argumentos del árbol para corregir las advertencias de Clippy. [`src/markdown.rs`](../src/markdown.rs) corrige el tratamiento de la barra de escape.

### 2. Interfaz y compilación de la revisión
- [`src/app/views.rs:263`](../src/app/views.rs#L263) muestra «Sin resultados» cuando el filtro no encuentra notas ni carpetas.
- [`src/markdown.rs:614`](../src/markdown.rs#L614) evita mostrar el cierre del bloque de código fuera de la línea que se está editando. Se mantienen el encabezado y el botón Copiar.
- [`src/app/views.rs`](../src/app/views.rs) desactiva el desplazamiento y parpadeo del cursor al reducir el movimiento.
- Se corrigió la visibilidad de los controles compartidos entre módulos y se habilitó la opción de compilación de las capturas. Los errores aparecieron al compilar la separación de archivos y la vista de revisión.

### 3. Empaquetado y pasada final
- [`scripts/package-linux.sh:10`](../scripts/package-linux.sh#L10) compila con el archivo de dependencias fijado. [El workflow](../.github/workflows/build-installers.yml#L123) ejecuta el script con Bash y prepara las dependencias de Linux.
- [`build.rs:41`](../build.rs#L41) incorpora los datos del producto a Windows y [`src/main.rs:22`](../src/main.rs#L22) establece el identificador de la aplicación en Linux.
- El MSI usa la versión interna 0.16.8 para actualizar la versión candidata 0.16.7. La matriz comprueba la actualización desde las versiones anteriores.
- La comprobación final ejecuta compilación, pruebas, Clippy y formato. Los resultados de cada ejecución están en GitHub Actions. Las pruebas no garantizan la ausencia de otros fallos.

## Interfaz por archivo

- [`src/app/theme.rs`](../src/app/theme.rs) reúne colores, medidas compartidas, apariencia y preferencia de movimiento.
- [`src/app/widgets.rs`](../src/app/widgets.rs) reúne controles, cursores de enlace, iconos, curvas de transición, sombras, destello, pulso y entrada escalonada de notas.
- [`src/app/views.rs`](../src/app/views.rs) organiza barra superior, biblioteca, editor, estado vacío, diálogos y ajustes. Las ventanas estrechas permiten abrir la biblioteca desde la barra superior.
- [`src/app.rs`](../src/app.rs) conserva el estado y las operaciones de archivos y guarda la preferencia «Reducir movimiento».
- [`src/markdown.rs`](../src/markdown.rs) dibuja el formato inmediato y los controles del código.
- [`docs/prototipo.html`](prototipo.html) conserva el prototipo como referencia.

## Diferencias observadas respecto al HTML

La comparación se hizo con la ventana de referencia de 1120 × 760. Las capturas de la aplicación proceden de Linux con renderizado gráfico virtual. La captura del HTML procede de Edge.

- La barra lateral usa el color indicado en la especificación. En el HTML, la regla de la barra lateral deja ver el fondo general.
- Las sombras y luces se dibujan mediante capas y formas de egui. Su suavidad y bordes dependen del renderizado y de la escala de pantalla.
- La entrada de la barra superior y la lateral usa opacidad. Las notas se deslizan de forma escalonada y el documento combina opacidad con desplazamiento vertical. El desenfoque y las transformaciones completas de entrada de CSS no se reproducen de forma idéntica.
- La luz del logotipo se aproxima con una forma translúcida. El espaciado de letras se interpola.
- Los diálogos y selectores de archivos dependen de egui o del sistema operativo. Sus controles y títulos pueden diferir entre plataformas.
- La captura estática no permite validar todas las curvas de movimiento. Las curvas se implementan por tiempo y se desactivan con «Reducir movimiento».
- La tipografía del HTML se carga desde Google Fonts. La aplicación utiliza las fuentes incluidas en el proyecto.
