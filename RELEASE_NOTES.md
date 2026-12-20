## T&M Notes v0.2.0 alpha

Esta versión alfa incorpora las funciones del editor de notas y los ajustes visuales de la versión anterior.

### Etiquetas de código en línea

- Las etiquetas se dibujan de nuevo con la misma tipografía, tamaño y métricas verticales del texto circundante.
- El fondo redondeado se calcula a partir de los glifos de la etiqueta.
- Se conserva el formato inmediato de Markdown en el editor.

### Editor

- Bloques de código con lenguaje, botón Copiar y cierre en una línea independiente.
- Diseño de cuaderno, modo oscuro y transiciones.
- Icono de cuaderno en tonos sepia y controles actualizados.

## Instaladores

- Windows x64 (.msi)
- macOS (.dmg)
- Linux Debian/Ubuntu (.deb)

El MSI utiliza internamente la versión 0.16.0 para actualizar instalaciones anteriores de 0.15.2. La aplicación sigue identificándose como v0.2.0 alpha. Los paquetes de Windows y macOS no están firmados digitalmente.

### Instalador de Windows

Se corrigió la numeración interna del MSI para que Windows reconozca la actualización desde 0.15.2. La compilación comprueba la instalación y actualización con el MSI anterior.
