# Kiroku

[![CI](https://github.com/Deathkuroneko/Kiroku/actions/workflows/ci.yml/badge.svg)](https://github.com/Deathkuroneko/Kiroku/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Deathkuroneko/Kiroku?display_name=tag)](https://github.com/Deathkuroneko/Kiroku/releases)
[![Platforms](https://img.shields.io/badge/platform-Windows%20%7C%20Linux-2ea44f)](https://github.com/Deathkuroneko/Kiroku/releases)
[![Tauri v2](https://img.shields.io/badge/Tauri-v2-24C8DB?logo=tauri&logoColor=white)](https://v2.tauri.app/)
[![Vue 3](https://img.shields.io/badge/Vue-3-4FC08D?logo=vuedotjs&logoColor=white)](https://vuejs.org/)
[![SQLite](https://img.shields.io/badge/SQLite-WAL%20%2B%20FTS5-003B57?logo=sqlite&logoColor=white)](https://www.sqlite.org/)

Aplicación de escritorio **offline-first** y multiplataforma (**Windows** y **Linux**) para organizar conocimiento técnico, biblioteca audiovisual/juegos, directorio de recursos/enlaces, cuaderno de notas Markdown y archivo privado en una única base de datos local SQLite.

### Principios de diseño
- **100% local y offline**: todos los datos viven en un único archivo `kiroku.db` y adjuntos `.avif` en el disco del usuario, sin servidores externos ni telemetría.
- **Portabilidad real**: rutas relativas normalizadas con `/`, mapeo de raíces de almacenamiento Windows/Linux, respaldos incrementales seguros para nube/NAS y paquetes portátiles `.dsbundle`.
- **Privacidad local**: el módulo `Vault` puede ocultarse al instante (`Ctrl+Shift+H`), quedar excluido del buscador global y de exportaciones generales, y proteger su desbloqueo con un PIN opcional hasheado (`SHA-256` con salt).

---

## Descarga e instalación

Descarga el instalador para tu sistema operativo desde la página de [**Releases**](https://github.com/Deathkuroneko/Kiroku/releases).

| Sistema operativo | Archivo recomendado | Notas / Instalación |
| --- | --- | --- |
| **Windows 10 / 11** (64-bit) | `Kiroku_<versión>_x64-setup.exe` (NSIS) | Instalador estándar recomendado. También disponible en formato `.msi`. Requiere WebView2 (incluido en Windows 10/11). |
| **Ubuntu / Linux Mint / Debian** | `Kiroku_<versión>_amd64.deb` | `sudo apt install ./Kiroku_<versión>_amd64.deb` |
| **Linux (portable / cualquier distro)** | `Kiroku_<versión>_amd64.AppImage` | `chmod +x Kiroku_<versión>_amd64.AppImage && ./Kiroku_<versión>_amd64.AppImage` |
| **Fedora / RHEL / openSUSE** | `Kiroku_<versión>-1.x86_64.rpm` | `sudo dnf install ./Kiroku_<versión>-1.x86_64.rpm` |

---

## Funcionalidades por módulo

### Tech
- Árbol jerárquico de 3 niveles (`Espacio › Sección › Tema`) con **ubicación directa flexible** (puedes guardar snippets directamente bajo un Espacio o Sección sin crear subniveles).
- Temas base (`Bookmark`) y temas vinculados con asociaciones cruzadas bidireccionales, 8 colores de sección con tinte lateral y menú contextual flotante (`+` / `⋯`).
- Snippets desplegables multibloque (código con resaltado `highlight.js` + bloques de texto), favoritos, enlaces externos clicables y **Galería Tech** con cuadrícula virtualizada (`@tanstack/vue-virtual`), buscador en vivo y visor HD.
- Modo visual opcional **Imagen / ComfyUI** con parseo de parámetros compactos (`p:29 cfg:5,5 m:euler_a p:normal`) y formato **Civitai / A1111** (`steps`, `cfgScale`, `sampler`, `Schedule type`, `seed`, `clipSkip`), además de plantilla rápida *Positivo / Negativo*.

### Media
- Organización en `Biblioteca › Colección` con ubicación directa opcional en Biblioteca.
- **Tarjetas estilo póster** a sangre completa (`2:3`) con degradado inferior, píldora de estado en mayúsculas, menú contextual (`⋮` Editar / Papelera) y extracto de sinopsis; al hacer clic abre un **modal horizontal amplio de solo lectura** con portada completa, títulos alternativos, detalles, enlaces y notas destacadas.
- Subtipos adaptativos: **Episódico** (estudio, temporadas, capítulos), **Juego** (desarrollador, plataforma, horas jugadas, progreso) y **General** (autor/editorial), con 7 estados (`Sin estado`, `Pendiente`, `Viendo`, `Jugando`, `Completado`, `En pausa`, `Abandonado`), tags multilingües, campos personalizados, vistas cuadrícula/lista y papelera con vaciado en lote.

### Recursos (Links)
- Directorio local rápido para herramientas, repositorios, modelos IA, documentación y referencias con **carpetas opcionales de 1 nivel** (al borrar una carpeta sus enlaces pasan a *Sin carpeta* sin perderse).
- **Tipos personalizables** (5 tipos base + opción *Otro* para crear nuevos tipos que se incorporan automáticamente a los filtros), favoritos, notas rápidas y papelera lógica con vaciado en lote.
- **Detección en vivo de URLs duplicadas** normalizando esquema, dominio y `/` final mientras preserva parámetros de query (`?v=1` vs `?v=2`), con acceso directo al registro existente o a la Papelera sin bloquear el guardado.
- **Tags multilingües globales con alta rápida** desde el propio formulario de recurso, integración completa con el buscador global `Ctrl+K`, el panel `Resumen` y exportación/importación `.dsbundle` con reconciliación bidireccional (`deletion_tombstones`).

### Notas
- Organización flexible en árbol plegable de 2 niveles (`Tema › Subtema`) con ubicación directa en Tema o notas sueltas en **Sin tema**, selector rápido de notas en el panel lateral sin abandonar el editor y papelera lógica con restauración en cascada.
- **Editor estilo Bloc de Notas** en texto plano o **Markdown ligero** con modos *Editar / Dividido / Vista previa*, barra de formato, **checklists interactivos**, tags globales multilingües con alta rápida y **pegado `Ctrl+V` de imágenes convertidas automáticamente a AVIF**.
- **Vista rápida seleccionable** para leer, marcar tareas y copiar texto limpio sin entrar al editor, además de **exportación individual** a `.txt`, `.md`, `.zip` (con imágenes AVIF originales) e **Imprimir / Guardar como PDF** con hoja limpia en modo claro.
- Integración completa con el buscador global `Ctrl+K`, el panel `Resumen`, limpieza automática/manual de imágenes huérfanas y paquetes `.dsbundle` con reconciliación bidireccional (`deletion_tombstones`).

### Vault
- Archivo privado para juegos/archivos locales o en servidor con estado de ejecución (`Portable`, `Instalable`, `Emulado`, `APK`, `Web`, `Otro`), estado de almacenamiento (`PC`, `Servidor`, `Ambos`, `Eliminado`, `Sin archivo`) e **identificación visual inteligente por tipo de archivo** (badges coloreados con mini-ícono por extensión `.MP4`, `.PDF`, `.ZIP`, `.EXE`, `.APK`, etc., placeholders semánticos cuando no hay portada y marca de agua sutil en el panel de archivo).
- Raíces de almacenamiento configurables con rutas independientes para Windows y Linux, apertura directa del archivo en el explorador del sistema (`reveal_in_file_manager`), verificador masivo de archivos locales rotos y detector de duplicados al escribir el título.
- **Modo Privacidad** instantáneo (`Ctrl+Shift+H`) y **PIN opcional** (4–8 dígitos almacenados con `salt` UUID + `SHA-256`). Con PIN activo, Kiroku arranca ocultando `Vault` automáticamente.

### Experiencia de formularios y Tags visuales
- **Protección contra cierre accidental y borradores automáticos (`sessionStorage`)**: todos los paneles de creación/edición bloquean el cierre por clic fuera o `Esc` con cambios pendientes; en modo creación conservan el borrador automáticamente (incluyendo portada AVIF) con indicador `Borrador restaurado` y botón `Limpiar borrador`, y en modo edición solicitan confirmación antes de descartar cambios.
- **Selector visual unificado de tags multilingües** (`TagFieldSelector` + `TagPickerDialog`): nube de chips coloreados clicables con buscador instantáneo `ES / EN / JP / Romaji / alias`, barra de alta rápida con los 8 colores, edición/borrado seguro inline y acceso directo al formulario multilingüe completo en `Media`, `Vault`, `Recursos` y `Notas`.

### Buscador global (`Ctrl+K`)
- Índice unificado `SQLite FTS5` con tokenizador `trigram` (y fallback `LIKE` para consultas de 1–2 caracteres).
- Normalización Unicode (`NFD → NFC`) que elimina acentos latinos mientras preserva kana, kanji y dakuten japoneses.
- Busca en títulos, alias `ES / EN / JP / Romaji`, tags multilingües, contenido de bloques de código y nombres de archivo, con popup rápido Top 5 y vista paginada completa.

### Motor de imágenes AVIF
- Conversión automática a **AVIF** (`image` + `ravif`) con generación de miniatura (`256px` en Tech, `512px` en Media/Vault), passthrough directo para archivos `.avif` ya válidos y deduplicación por `SHA-256`.
- Cola en segundo plano (`UploadQueueBanner`) que permite pulsar **Guardar** mientras una portada sigue convirtiéndose y vincularla automáticamente al terminar.
- Limpieza automática de adjuntos huérfanos al reemplazar/borrar definitivamente (protegiendo elementos en Papelera) y barrido manual desde Configuración.

### Resumen y pantalla de inicio
- Vista **Resumen** (`SystemOverviewView`) con métricas generales, uso de almacenamiento `kiroku.db` + barra proporcional AVIF por módulo, estado de salud del respaldo incremental, actividad reciente y acceso rápido a favoritos (respetando estrictamente el Modo Privacidad de `Vault`).
- **Pantalla de inicio configurable** desde Configuración (`Tech`, `Media`, `Recursos`, `Notas` o `Resumen`) e indicador discreto de estado de respaldo en la barra lateral.

### Respaldos, paquetes `.dsbundle` e importador v1
- **Respaldo incremental y automático al iniciar**: snapshot SQLite íntegro en caliente (`VACUUM INTO`), copia incremental solo de archivos `.avif` nuevos, política de retención configurable, **respaldo automático silencioso al abrir Kiroku** (`Desactivado`, `Diario`, `Semanal`, `Mensual` — omitido sin errores si el destino no está conectado) y restauración segura mediante `kiroku.db.pending_restore` al reiniciar.
- **Paquetes portátiles `.dsbundle`** (ZIP con JSON comprimido `Deflated` e imágenes `.avif` en `Stored`): exportación completa, por módulo o por **selección personalizada** (arrastrando automáticamente padres, tags, raíces y adjuntos); vista previa con estrategia `Omitir` o `Sobrescribir` y **reconciliación bidireccional** basada en lápidas de borrado (`deletion_tombstones`):
  - Detecta registros locales ausentes en el paquete (*Eliminados en origen* vs *Solo en este equipo*) permitiendo conservarlos o enviarlos de forma segura a la Papelera.
  - Detecta registros entrantes ya eliminados localmente para evitar resucitarlos por accidente (omitirlos por defecto o recuperarlos selectivamente).
- **Importador v1**: migración directa desde respaldos JSON legacy (`v1.9.8` y similares) con resolución de adjuntos.
- **Personalización**: tema oscuro/claro, escala de interfaz (`90%`, `100%`, `110%`, `120%`), vista inicial y reinicio controlado de biblioteca (*Zona de peligro*).

### Atajos de teclado

| Atajo | Contexto | Acción |
| --- | --- | --- |
| `Ctrl+K` / `Cmd+K` | Global | Enfoca el buscador global y selecciona el texto actual |
| `Ctrl+Shift+H` | Global | Oculta `Vault` al instante o solicita el PIN para mostrarlo |
| `Ctrl+V` | Área de portada (`CoverUploader`) | Pega una imagen directamente desde el portapapeles |
| `Ctrl+Enter` / `Cmd+Enter` | Editor de snippets (`Tech`) | Guarda el snippet actual |
| `Tab` | Bloques de código/texto (`Tech`) | Inserta 2 espacios de indentación |
| `←` / `→` | Galería Tech ampliada | Navega a la imagen anterior / siguiente |
| `Esc` | Lightbox, Galería Tech o buscador | Cierra primero la imagen ampliada o el popup activo |

---

## Arquitectura técnica

```mermaid
flowchart LR
    UI["Frontend Vue 3 + TypeScript\n(Pinia Stores · PrimeVue v4 · Tailwind v4)"]
    IPC["Tauri v2 IPC\n(invoke · events: image-progress, backup-progress)"]
    APP["Capa Application (Rust)\ntech / media / vault / privacy / reset\nattachment_cleanup · importer_v1 · backups"]
    REPO["Repositorios & SQLite\nkiroku.db (WAL · FK · FTS5 trigram)"]
    AVIF["Motor AVIF\n(image + ravif · passthrough · SHA-256)"]
    FS["Sistema de archivos local\napp_data_dir/kiroku.db\napp_data_dir/attachments/{tech,media,vault}/thumb"]

    UI <--> IPC
    IPC <--> APP
    APP <--> REPO
    APP <--> AVIF
    REPO <--> FS
    AVIF <--> FS
```

### Ubicación de datos locales (`app_data_dir`)
Kiroku usa el identificador `app.kiroku.desktop`:
- **Windows**: `%APPDATA%\app.kiroku.desktop\`
- **Linux**: `~/.local/share/app.kiroku.desktop/` (o `$XDG_DATA_HOME/app.kiroku.desktop/`)

Dentro se almacenan `kiroku.db` y `attachments/{tech,media,vault,notes}/` (con subcarpetas `thumb/`).

### Cómo funcionan los respaldos incrementales con OneDrive / Google Drive / NAS
Sincronizar directamente un archivo SQLite en modo WAL mientras está abierto puede corromper la base. Kiroku evita ese problema generando respaldos hacia una carpeta externa de sincronización:
1. Ejecuta `VACUUM INTO` sobre la base abierta para producir un archivo autocontenido e íntegro en `<destino>/snapshots/kiroku_YYYY-MM-DD_HH-MM-SS.db`.
2. Copia hacia `<destino>/attachments/` únicamente los `.avif` que no existan aún en destino (al nombrarse por su hash `SHA-256`, los archivos ya sincronizados se omiten en milisegundos).
3. Aplica retención eliminando los snapshots más antiguos por encima del límite configurado.
4. Al restaurar un snapshot, Kiroku valida la cabecera SQLite, copia el archivo a `kiroku.db.pending_restore` y al reiniciar elimina `WAL/SHM`, respalda la base previa en `kiroku.db.pre_restore.bak` y activa la copia restaurada sin bloqueos de archivo.

### Estructura del repositorio

```text
Kiroku/
├── .github/workflows/
│   ├── ci.yml                  # Build frontend + cargo test en Ubuntu 22.04
│   └── release.yml             # Compilación de instaladores Windows + Linux (draft release)
├── src/
│   ├── api/                    # Wrappers IPC tipados (core, tech, mediaModule, links, notes, vault, backup, search, system)
│   ├── features/
│   │   ├── backups/            # Respaldo incremental, exportación/importación .dsbundle y reconciliación bidireccional
│   │   ├── links/              # Módulo Recursos (carpetas 1 nivel, filtros, detección de duplicados, drawer y papelera)
│   │   ├── media/              # Biblioteca Media (árbol, tarjetas, detalle, formulario, papelera)
│   │   ├── notes/              # Módulo Notas (árbol Tema/Subtema, editor Markdown, vista rápida, exportación .txt/.md/.zip/PDF y papelera)
│   │   ├── settings/           # Tags globales, raíces, importador v1, apariencia/escala/inicio, PIN y zona de peligro
│   │   ├── system/             # Vista Resumen (métricas, almacenamiento AVIF, salud de respaldo, recientes y favoritos)
│   │   ├── tech/               # Espacios/Secciones/Temas, snippets multibloque, comfyMeta, galería virtualizada y papelera
│   │   └── vault/              # Archivo privado, lista/galería, verificador local y papelera
│   ├── shared/                 # AppShell, GlobalSearchBar, CoverUploader, ImageLightbox, UploadQueueBanner, VaultPinDialog
│   ├── stores/                 # Pinia stores (ui, core, search, tech, media, links, notes, vault, uploadQueue)
│   └── types/                  # Interfaces y DTOs TypeScript
├── src-tauri/
│   ├── migrations/
│   │   ├── 0001_initial_schema.sql
│   │   ├── 0002_flexible_placement.sql
│   │   ├── 0003_deletion_tombstones.sql
│   │   ├── 0004_links.sql
│   │   └── 0005_notes.sql
│   ├── src/
│   │   ├── domain/             # Entidades, inputs y validaciones
│   │   ├── infrastructure/     # SQLite WAL/FTS5, normalizador Unicode, motor AVIF, os_utils y repositorios
│   │   ├── application/        # Servicios de negocio, exportación de notas, resumen, limpieza huérfanos, PIN, reset, importer_v1 y backups/
│   │   └── commands/           # Comandos Tauri IPC
│   └── tests/                  # 12 suites de pruebas de integración Rust (45 pruebas)
├── package.json
└── README.md
```

---

## Capturas

<!--
Agrega tus capturas en `docs/screenshots/` y descomenta este bloque cuando estén listas:

| Tech | Media |
| --- | --- |
| ![Módulo Tech](docs/screenshots/tech.png) | ![Módulo Media](docs/screenshots/media.png) |

| Vault | Respaldos |
| --- | --- |
| ![Módulo Vault](docs/screenshots/vault.png) | ![Respaldos y .dsbundle](docs/screenshots/backups.png) |
-->

*Pendiente de añadir capturas de pantalla en `docs/screenshots/`.*

---

## Desarrollo, pruebas y CI/CD

### Requisitos previos
- **Node.js** 20+ (recomendado 22 LTS) y **npm**
- **Rust** estable (`rustup`)
- **Windows**: Visual Studio Build Tools (*Desktop development with C++*) y WebView2.
- **Linux (Ubuntu / Linux Mint / Debian)**:
  ```bash
  sudo apt-get update
  sudo apt-get install -y \
    libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev \
    patchelf build-essential curl wget file libxdo-dev libssl-dev
  ```

### Comandos principales
```bash
# Instalar dependencias de frontend
npm install

# Ejecutar Kiroku en modo desarrollo (ventana nativa Tauri + HMR)
npm run tauri dev

# Validar tipos TypeScript y compilar bundle de producción del frontend
npm run build

# Ejecutar toda la suite de pruebas de integración en Rust
cargo test --manifest-path src-tauri/Cargo.toml

# Compilar instaladores nativos de producción
npm run tauri build
```

### Suites de pruebas (`src-tauri/tests/`)
`cargo test --manifest-path src-tauri/Cargo.toml` ejecuta **12 suites (45 pruebas de integración)** sobre SQLite en memoria y directorios temporales:
- `db_and_search.rs` (5): migraciones, repositorios core, normalizador + FTS5 trigram, aislamiento de privacidad de Vault, importador v1 y passthrough AVIF.
- `vault_tests.rs` (5): CRUD Vault, tags multilingües, detección de duplicados, papelera/restauración, aislamiento en búsqueda global y formateo de argumentos Windows Explorer.
- `media_tests.rs` (3): árbol Media con conteos exactos, subtipos adaptativos, movimiento entre colecciones, búsqueda multilingüe, papelera y reindexación de tags.
- `tech_tests.rs` (4): árbol de 4 niveles, asociaciones cruzadas entre temas, búsqueda en bloques de código, favoritos, colapso de bloques, papelera y galería.
- `stabilization_4d_tests.rs` (3): limpieza de adjuntos huérfanos protegiendo Papelera, ubicación flexible ocultando nodos `is_system_default` y vinculación diferida `attach_cover_to_entity`.
- `polish_4e_tests.rs` (3): vaciado en lote de papelera (`empty_trash`) en los 3 módulos, ciclo de vida completo de PIN con hash salteado y reinicio total conservando `app_settings`.
- `backups_tests.rs` (2): respaldo incremental (`VACUUM INTO`, deduplicación AVIF, retención y staging de restauración) y exportación/inspección/importación `.dsbundle` con estrategias `skip` y `overwrite`.
- `overview_21a_tests.rs` (2): métricas del panel `Resumen` con aislamiento estricto de `Vault` y diagnóstico de salud de respaldos incrementales.
- `reconciliation_21b_tests.rs` (4): ciclo de vida de `deletion_tombstones`, reconciliación bidireccional `.dsbundle` (descarte seguro a Papelera y prevención de resurrección de registros eliminados localmente), privacidad de `Vault`, soporte `custom` y retrocompatibilidad `v2.0.x`.
- `links_22a_tests.rs` (5): carpetas de 1 nivel y preservación de links al borrarlas, normalización y detección de URLs duplicadas, filtros/paginación/búsqueda global y reindexación de tags, reconciliación bidireccional `.dsbundle` + compatibilidad legacy, e integración con `Resumen` y `reset`.
- `notes_23a_tests.rs` (6): árbol flexible `Tema › Subtema` con cascada a papelera y restauración, filtros/paginación/búsqueda global y reindexación de tags, adjuntos AVIF con protección en papelera y limpieza de huérfanos, exportación individual `.txt` / `.md` / `.zip`, reconciliación bidireccional `.dsbundle` + compatibilidad legacy, e integración con `Resumen` y `reset`.
- `auto_backup_24c_tests.rs` (3): retrocompatibilidad JSON de `backup_config` sin frecuencia, validación de frecuencias, estados `disabled` y `target_unavailable` sin error, umbrales `daily` / `weekly` / `monthly` y ejecución automática de snapshot preservando configuración.

### CI/CD (GitHub Actions)
- **`.github/workflows/ci.yml`**: se ejecuta en `push` a `main` y en `pull_request` sobre `ubuntu-22.04`, verificando `npm ci && npm run build` y `cargo test`.
- **`.github/workflows/release.yml`**: se dispara manualmente (`workflow_dispatch`) o al publicar una etiqueta `v*` (`git tag v2.0.0 && git push origin v2.0.0`). Compila instaladores en paralelo para `windows-latest` y `ubuntu-22.04` mediante `tauri-apps/tauri-action@v0` y crea un borrador de Release en GitHub.

### Regenerar íconos de la aplicación
A partir de un PNG cuadrado de `1024×1024`:
```bash
npx tauri icon ruta/a/tu-icono-1024x1024.png
```
