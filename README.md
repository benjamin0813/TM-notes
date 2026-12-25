# T&M Notes

[![CI](https://github.com/benjamin0813/TM-notes/actions/workflows/check-020.yml/badge.svg?branch=main)](https://github.com/benjamin0813/TM-notes/actions/workflows/check-020.yml)
[![Licencia: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE-MIT)

Aplicación de escritorio para crear y organizar notas de texto y Markdown, desarrollada en Rust con egui/eframe.

## Descargar

La versión actual es **0.2.0**. Los instaladores están disponibles en [Releases](https://github.com/benjamin0813/TM-notes/releases/latest).

| Sistema | Instalador |
| --- | --- |
| Windows x64 | [TM-Notes-0.2.0-Windows-x64.msi](https://github.com/benjamin0813/TM-notes/releases/download/v0.2.0/TM-Notes-0.2.0-Windows-x64.msi) |
| macOS | [TM-Notes-macos.dmg](https://github.com/benjamin0813/TM-notes/releases/download/v0.2.0/TM-Notes-macos.dmg) |
| Debian / Ubuntu amd64 | [tm-notes_0.2.0_amd64.deb](https://github.com/benjamin0813/TM-notes/releases/download/v0.2.0/tm-notes_0.2.0_amd64.deb) |

Los instaladores no están firmados ni notarizados. Es posible que el sistema operativo muestre advertencias al instalarlos o abrirlos. Descarga los archivos solo de la página oficial del proyecto y continúa únicamente si confías en su procedencia.

### Instalación

**Windows**

1. Abre el archivo `.msi` descargado.
2. Si aparece el aviso «Windows protegió tu PC», selecciona **Más información** y después **Ejecutar de todas formas**.

**macOS**

1. Abre el archivo `.dmg`.
2. Arrastra **T&M Notes** a la carpeta **Aplicaciones**.
3. Si Gatekeeper bloquea la aplicación, haz clic derecho sobre ella y selecciona **Abrir**.

Como alternativa, puedes quitar la marca de cuarentena desde Terminal:

```sh
xattr -dr com.apple.quarantine "/Applications/T&M Notes.app"
```

**Debian / Ubuntu**

Instala el paquete descargado con:

```sh
sudo apt install ./tm-notes_0.2.0_amd64.deb
```

El paquete declara e instala estas dependencias del sistema: `shared-mime-info`, `libc6`, `libgcc-s1`, `libgl1`, `libegl1`, `libx11-6`, `libxcursor1`, `libxfixes3`, `libxi6`, `libxkbcommon0`, `libxkbcommon-x11-0`, `libxrandr2`, `libwayland-client0`, `libwayland-cursor0` y `libwayland-egl1`.

## Funciones

- Crear varias notas y carpetas, incluidas carpetas anidadas.
- Editar el título y el contenido de cada nota.
- Abrir y guardar archivos `.txt` y `.md`.
- Guardar y abrir cuadernos `.mdfz` con todas sus notas y carpetas.
- Buscar notas por título o contenido.
- Guardar cambios pendientes antes de abrir otro archivo.
- Formato Markdown inmediato en el editor, con títulos, énfasis, código, citas, listas, tareas y enlaces.
- Apariencia de papel sepia, modo oscuro, tipografías incluidas y animaciones del cursor y los controles.

![Captura de T&M Notes mostrando la biblioteca de notas a la izquierda y el editor Markdown en el panel principal](https://github.com/user-attachments/assets/bd0bdfa7-66d9-46bd-8ac7-94be211da82d)

## Formatos

| Extensión | Uso |
| --- | --- |
| `.txt` | Texto plano. |
| `.md` | Markdown o texto sin formato. |
| `.mdfz` | Cuaderno T&M Notes en un contenedor ZIP con compresión DEFLATE nivel 9. |
| `.mdiz` | Documento Markdown con imágenes en un contenedor ZIP con compresión DEFLATE nivel 9. |

Un archivo `.mdfz` es un ZIP que contiene `manifest.json` y los contenidos Markdown bajo `notes/`. El manifiesto registra la versión del formato, el nombre del creador y las relaciones entre carpetas y notas; las rutas de las notas reflejan la jerarquía de carpetas. Las notas se guardan como UTF-8 y se pueden recuperar con herramientas ZIP estándar.

El nombre del creador es **metadato informativo, no una firma criptográfica**: el formato no verifica identidad ni protege contra modificaciones. No uses ese campo como prueba de autenticidad.

## Cuadernos vinculados y Markdown con imágenes

En la biblioteca, usa **Vincular…** para mostrar otro cuaderno o **Nuevo destino…** para crear uno. Arrastra una nota a una carpeta o a la raíz de cualquiera de los dos cuadernos. Si el cuaderno actual aún no está guardado como .mdfz, la aplicación pedirá guardarlo antes del traslado.

También puedes arrastrar archivos .md, .markdown o .mdiz desde el explorador a la biblioteca. Las imágenes locales PNG y JPEG referenciadas por un Markdown se incorporan al importarlo cuando están disponibles junto al archivo.

Para crear un .mdiz, selecciona una nota, pulsa **Adjuntar imagen…** y después **Exportar .mdiz…**. El archivo ZIP contiene `document.md`, `manifest.json` y las imágenes en `images/`. Los cuadernos .mdfz guardados con esta versión usan el formato 2. La aplicación también abre cuadernos del formato 1.

## Desarrollo

### Requisitos

- Rust estable y Cargo.
- En Linux, las bibliotecas de desarrollo necesarias para compilar la interfaz gráfica:

```sh
sudo apt-get update
sudo apt-get install -y build-essential libxkbcommon-dev libxkbcommon-x11-dev libx11-xcb-dev libegl1-mesa-dev libgl1-mesa-dev
```

### Compilar y comprobar

Desde la raíz del repositorio:

```sh
cargo build --release --locked
cargo test --release --locked
cargo clippy --all-targets --release --locked -- -D warnings
cargo fmt --all -- --check
```

La comprobación de CI también ejecuta Clippy con todas las opciones habilitadas:

```sh
cargo clippy --all-targets --all-features --release --locked -- -D warnings
```

Para ejecutar la aplicación durante el desarrollo:

```sh
cargo run
```

### Compilar instaladores

El workflow **Build installers** compila los tres paquetes en sus respectivos runners. También se puede reproducir localmente con las herramientas de cada plataforma:

- **Windows:** compila con `cargo build --release --locked`, instala WiX Toolset 4.0.6 mediante `dotnet tool install wix --version 4.0.6 --tool-path <directorio>`, agrega la extensión `WixToolset.UI.wixext/4.0.6` y ejecuta `wix build packaging/windows/installer.wxs` con las definiciones `AppExe`, `Version` e `IconPath` indicadas en `.github/workflows/build-installers.yml`. La versión interna del MSI se toma de `packaging/windows/installer-version.txt`.
- **macOS:** instala cargo-bundle con `cargo install cargo-bundle --locked`, ejecuta `cargo bundle --release --format osx`, prepara los metadatos con `python3 scripts/macos-bundle-metadata.py <ruta-al-app>` y crea la imagen con `hdiutil`.
- **Debian / Ubuntu:** ejecuta `bash scripts/package-linux.sh`. El script compila la aplicación y genera el paquete con `dpkg-deb`.

Los nombres y rutas de salida se definen en los scripts y en el workflow de compilación.

## Estado del proyecto

T&M Notes es un proyecto personal. Se ofrece sin soporte, mantenimiento garantizado ni garantías de funcionamiento.

## Problemas y sugerencias

Para informar de errores o proponer cambios, abre un [issue en GitHub](https://github.com/benjamin0813/TM-notes/issues). Consulta también [cómo contribuir](CONTRIBUTING.md) y [cómo informar una vulnerabilidad de seguridad](SECURITY.md).

## Licencia

El código se distribuye bajo una licencia dual: puedes elegir entre **MIT** o **Apache-2.0**. Consulta [LICENSE-MIT](LICENSE-MIT) y [LICENSE-APACHE](LICENSE-APACHE).

Las tipografías incluidas en `assets/fonts` conservan sus propias licencias SIL Open Font License (OFL), indicadas en los archivos de licencia de esa carpeta.
