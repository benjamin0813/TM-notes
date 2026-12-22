# T&M Notes

Aplicación de escritorio hecha en Rust para crear y editar notas de texto y Markdown, organizadas en carpetas. La interfaz busca mantener el foco en la escritura con una biblioteca lateral, un editor amplio y controles discretos.

## Funciones

- Crear varias notas y carpetas, incluidas carpetas anidadas.
- Editar el título y el contenido de cada nota.
- Abrir y guardar archivos `.txt` y `.md`.
- Guardar y abrir cuadernos `.mdfz` con todas sus notas y carpetas.
- Buscar notas por título o contenido.
- Guardar cambios pendientes antes de abrir otro archivo.
- Formato Markdown inmediato en el editor, con títulos, énfasis, código, citas, listas, tareas y enlaces.
- Apariencia de papel sepia, modo oscuro, tipografías incluidas y animaciones del cursor y los controles.

<img width="1390" height="906" alt="image" src="https://github.com/user-attachments/assets/bd0bdfa7-66d9-46bd-8ac7-94be211da82d" />

## Formatos

| Extensión | Uso |
| --- | --- |
| `.txt` | Texto plano. |
| `.md` | Markdown o texto sin formato. |
| `.mdfz` | Cuaderno T&M Notes en un contenedor ZIP con compresión DEFLATE nivel 9. |
| `.mdiz` | Documento Markdown con imágenes en un contenedor ZIP con compresión DEFLATE nivel 9. |

Un archivo `.mdfz` es un ZIP que contiene `manifest.json` y los contenidos Markdown bajo `notes/`. El manifiesto registra la versión del formato, el nombre del creador y las relaciones entre carpetas y notas; las rutas de las notas reflejan la jerarquía de carpetas. Las notas se guardan como UTF-8 y se pueden recuperar con herramientas ZIP estándar.

El nombre del creador es **metadato informativo, no una firma criptográfica**: el formato no verifica identidad ni protege contra modificaciones. No uses ese campo como prueba de autenticidad.

## Desarrollo

Requisitos: Rust y Cargo instalados.

```sh
cargo run
```

La aplicación usa `eframe/egui` para la interfaz y `rfd` para los diálogos de archivos. El editor conserva el texto Markdown original al guardar. Los delimitadores se muestran atenuados en la línea activa. Las fuentes incluidas y sus licencias se encuentran en `assets/fonts`.

## Instaladores

Los instaladores para Windows (`.msi`), macOS (`.dmg`) y Debian/Ubuntu (`.deb`) se generan manualmente desde **Actions → Build installers → Run workflow**. Descarga el artefacto correspondiente al finalizar el flujo.

En Debian o Ubuntu puedes instalar el paquete descargado con:

```sh
sudo apt install ./tm-notes_*.deb
```

Los paquetes no están firmados con certificados comerciales; Windows y macOS pueden mostrar una advertencia al instalarlos o abrirlos.

## Cuadernos vinculados y Markdown con imágenes

En la biblioteca, usa **Vincular…** para mostrar otro cuaderno o **Nuevo destino…** para crear uno. Arrastra una nota a una carpeta o a la raíz de cualquiera de los dos cuadernos. Si el cuaderno actual aún no está guardado como .mdfz, la aplicación pedirá guardarlo antes del traslado.

También puedes arrastrar archivos .md, .markdown o .mdiz desde el explorador a la biblioteca. Las imágenes locales PNG y JPEG referenciadas por un Markdown se incorporan al importarlo cuando están disponibles junto al archivo.

Para crear un .mdiz, selecciona una nota, pulsa **Adjuntar imagen…** y después **Exportar .mdiz…**. El archivo ZIP contiene `document.md`, `manifest.json` y las imágenes en `images/`. Los cuadernos .mdfz guardados con esta versión usan el formato 2. La aplicación también abre cuadernos del formato 1.

## Licencia

El proyecto se distribuye bajo MIT o Apache-2.0, a elección del usuario. Las tipografías de `assets/fonts` conservan sus propias licencias.
