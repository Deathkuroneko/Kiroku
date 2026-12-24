# Kiroku

Aplicación de escritorio **offline-first** y multiplataforma (**Windows** y **Linux**) construida con **Tauri v2 + Rust + SQLite (WAL + FTS5 trigram)** y **Vue 3 + TypeScript + Tailwind CSS v4 + PrimeVue v4**.

## Módulos principales

- **Tech**: Base de conocimiento técnico organizada en `Espacio › Sección › Tema` (con ubicación directa flexible), snippets multibloque de código (`highlight.js`) y texto, soporte visual para metadatos ComfyUI / Civitai / A1111, favoritos y Galería Tech.
- **Media**: Biblioteca visual de entretenimiento organizada en `Biblioteca › Colección` con subtipos adaptativos (`Episódico`, `Juego`, `General`), 7 estados, tags multilingües (`ES / EN / JP / Romaji`) y vistas en cuadrícula/lista.
- **Vault**: Archivo privado con gestión de raíces de almacenamiento multiplataforma (Windows/Linux), verificación de archivos locales, detector de duplicados, **Modo Privacidad** (`Ctrl+Shift+H`) y **PIN opcional** (hash `SHA-256` con salt).
- **Respaldos y Exportaciones**: Respaldos incrementales compatibles con carpetas locales, OneDrive/Google Drive Desktop o servidor (`VACUUM INTO` + sincronización incremental de `.avif` + retención de snapshots), restauración segura al arranque y paquetes portátiles `.dsbundle` (completo, por módulo o selección personalizada).
- **Buscador Global (`Ctrl+K`)**: Búsqueda instantánea normalizada en español, inglés, japonés (kana/kanji preservando dakuten) y romaji con SQLite FTS5 trigram.

## Stack técnico y estructura

- **Backend**: Rust, Tauri v2, SQLx (`sqlite`), `image` + `ravif` (motor AVIF con passthrough nativo), `zip`, `sha2`, `unicode-normalization`.
- **Frontend**: Vue 3 (`<script setup>`), TypeScript, Vite, Pinia, VueUse, Tailwind CSS v4, PrimeVue v4 (`Aura`), `@lucide/vue`, `highlight.js`.

```text
Kiroku/
├── src/                        # Frontend Vue 3 + TypeScript
│   ├── api/                    # Invocadores tipados IPC hacia Rust
│   ├── features/               # Módulos: tech, media, vault, backups, settings
│   ├── shared/                 # AppShell, GlobalSearchBar, CoverUploader, Lightbox, PIN
│   ├── stores/                 # Stores Pinia (ui, core, search, tech, media, vault, uploadQueue)
│   └── types/                  # DTOs e interfaces TypeScript
├── src-tauri/                  # Backend Rust + Tauri v2
│   ├── migrations/             # Migraciones SQLite (WAL + FTS5 + ubicación flexible)
│   ├── src/
│   │   ├── domain/             # Modelos y validaciones
│   │   ├── infrastructure/     # SQLite, motor AVIF, normalizador, repositorios
│   │   ├── application/        # Servicios de negocio, importer v1, backups/.dsbundle
│   │   └── commands/           # Comandos Tauri IPC
│   └── tests/                  # Pruebas de integración Rust (SQLite en memoria y temporal)
└── .github/workflows/          # CI (ci.yml) y Releases Windows/Linux (release.yml)
```

## Requisitos y desarrollo

### Requisitos previos
- **Node.js** 20+ (recomendado 22 LTS) y **npm**
- **Rust** estable (`rustup`)
- **Windows**: Visual Studio Build Tools (Desktop development with C++) y WebView2 (incluido en Windows 10/11).
- **Linux (Ubuntu / Linux Mint / Debian)**:
  ```bash
  sudo apt-get update
  sudo apt-get install -y \
    libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev \
    patchelf build-essential curl wget file libxdo-dev libssl-dev
  ```

### Comandos principales
```bash
# Instalar dependencias frontend
npm install

# Ejecutar en modo desarrollo (ventana nativa Tauri + HMR)
npm run tauri dev

# Compilar frontend (TypeScript + Vite)
npm run build

# Ejecutar todas las pruebas de integración del backend Rust
cargo test --manifest-path src-tauri/Cargo.toml

# Generar instalador de producción (.exe NSIS en Windows / .deb y .AppImage en Linux)
npm run tauri build
```

## Actualizar íconos personalizados

Para regenerar automáticamente todos los tamaños de ícono (`.ico`, `.icns`, `.png` para Windows, Linux y tray) a partir de un PNG cuadrado de alta resolución (`1024×1024`):

```bash
npx tauri icon ruta/a/tu-icono-1024x1024.png
```
