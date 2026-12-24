# Informe Detallado del Proyecto: DevSnippets (v1.9.8)

> **Propósito de este documento:** Presentar una visión integral, clara y estructurada del estado actual de **DevSnippets**, abarcando su propósito, arquitectura tecnológica, modelo de organización, funcionalidades implementadas, optimizaciones de rendimiento/calidad y consideraciones estratégicas para su presentación, operación y evolución futura.

---

## 1. Resumen Ejecutivo y Propósito del Proyecto

**DevSnippets** (identificado en interfaz como *DevSnippets Ultra*, actualmente en su versión **1.9.8**) es una **aplicación de escritorio nativa, 100% offline-first y multi-estructura** diseñada para centralizar, organizar y consultar información de forma rápida, visual y privada.

A diferencia de los gestores tradicionales que solo guardan texto plano o código, DevSnippets resuelve dos necesidades complementarias dentro de un mismo entorno unificado:

1. **Base de Conocimiento Técnico (`TECH`)**: Permite estructurar fragmentos de código, comandos, guías paso a paso, notas técnicas e imágenes de referencia (diagramas, capturas) con resaltado de sintaxis y copiado inmediato.
2. **Biblioteca Visual / Multimedia (`MEDIA`)**: Funciona como un catálogo visual enriquecido con portadas de alta calidad, metadatos adaptables (series/anime, videojuegos o colecciones generales), seguimiento de estado, etiquetas globales, enlaces externos y campos personalizados.

### Propuesta de Valor para el Cliente Final
* **Privacidad y autonomía total (Offline-First):** No depende de servidores externos, suscripciones ni conexión a internet. Toda la base de datos y las imágenes viven localmente en la carpeta `Documentos/DevSnippets` del usuario.
* **Ultra ligero y de alto rendimiento:** Gracias a su arquitectura nativa con **Tauri v2 + Rust**, el instalador completo para Windows pesa apenas **~3.59 MB** (compresión LZMA), frente a los 80–150 MB que suelen ocupar aplicaciones basadas en Electron, consumiendo una fracción de la memoria RAM.
* **Calidad visual con mínimo peso:** Todas las imágenes adjuntas se convierten automáticamente mediante un motor nativo en Rust al formato moderno **AVIF**, generando además miniaturas optimizadas para que las galerías carguen de forma instantánea.

---

## 2. Arquitectura y Tecnologías Utilizadas

El proyecto emplea una arquitectura híbrida de escritorio moderna: un **núcleo nativo en Rust** encargado del acceso al sistema de archivos, diálogos del sistema y procesamiento intensivo de imágenes, conectado a una **interfaz web modular sin frameworks pesados** (cero sobrecarga de dependencias externas).

```mermaid
flowchart LR
    subgraph UI["Interfaz de Escritorio (Frontend Modular)"]
        HTML["HTML5 Semántico + CSS3 Temas"]
        JS["Módulos JS Vanilla (Render, Editor, Search, Sidebar, Tags, Gallery)"]
        LIBS["Librerías Locales Offline: Highlight.js, SortableJS, Lucide"]
    end

    subgraph CORE["Núcleo Nativo (Tauri v2 + Rust)"]
        IPC["Puente IPC + Eventos en Tiempo Real"]
        IMG["Motor de Imágenes Rust (image + ravif -> AVIF 4K & Thumbnails)"]
        PLUGINS["Plugins Nativos: FS, Dialog, Asset Protocol"]
    end

    subgraph DISK["Almacenamiento Local (Documentos/DevSnippets)"]
        JSON["snippets.json (Base de Datos v2)"]
        ATT["attachments/ (media & technical + /thumb en AVIF)"]
        PREFS["Preferencias UI y Borradores (localStorage)"]
    end

    UI <--> IPC
    IPC <--> IMG
    IPC <--> PLUGINS
    IMG --> ATT
    PLUGINS <--> JSON
    PLUGINS <--> ATT
    UI <--> PREFS
```

### Desglose del Stack Tecnológico

| Capa | Tecnología / Librería | Rol en el Proyecto |
| :--- | :--- | :--- |
| **Contenedor de Escritorio** | **Tauri v2 (`2.11.1`)** | Empaquetado nativo, ventana de escritorio (`1280×800` redimensionable), comunicación segura entre interfaz y sistema operativo, y protocolo `asset://` para leer imágenes desde disco. |
| **Backend Nativo** | **Rust (edición 2021)** | Procesamiento multihilo de imágenes sin congelar la interfaz, lectura/escritura segura y comandos nativos. |
| **Motor Gráfico / Compresión** | **`image` (`0.25.6`) + `ravif` (`0.11.20`) + `rgb` (`0.8.53`)** | Decodificación de imágenes (`PNG`, `JPG`, `JPEG`, `WebP`, `AVIF`), redimensionado de alta precisión (**Lanczos3**) y codificación nativa a **AVIF**. |
| **Plugins del Sistema** | **`tauri-plugin-fs`, `tauri-plugin-dialog`, `tauri-plugin-log`** | Acceso recursivo controlado a `Documentos/DevSnippets`, explorador nativo de archivos para seleccionar imágenes y diagnóstico en modo desarrollo. |
| **Interfaz de Usuario** | **HTML5 + CSS3 Modular + Vanilla JavaScript (ES6+)** | Arquitectura limpia dividida en módulos especializados por responsabilidad (sin dependencias de compilación ni frameworks pesados). |
| **Resaltado de Código** | **Highlight.js** (local, tema `github-dark-dimmed`) | Coloreado automático de sintaxis de múltiples lenguajes de programación totalmente offline. |
| **Drag & Drop** | **SortableJS** (local) | Reordenamiento fluido mediante arrastrar y soltar en todos los niveles jerárquicos. |
| **Iconografía** | **Lucide Icons** (local) | Sistema de íconos vectoriales SVG limpios y consistentes en toda la aplicación. |
| **Empaquetado / Distribución** | **NSIS (Windows x64) / App Bundle** | Instalador profesional para Windows con compresión LZMA, instalación a nivel de equipo (`perMachine`), selector de idioma (**Español / Inglés**) y acceso directo en Menú Inicio. |

> [!NOTE]
> **Compatibilidad dual (Resiliencia):** Aunque la aplicación está pensada para ejecutarse como app de escritorio con Tauri, incluye detección automática de entorno: si llegara a abrirse en un navegador web estándar, cambia transparentemente su almacenamiento a `localStorage` e imágenes en formato Base64 para seguir funcionando.

---

## 3. Divisiones y Subdivisiones Actuales (Modelo Multi-Estructura)

La base de datos organiza toda la información bajo dos grandes estructuras independientes que conviven en la misma interfaz, diferenciadas visualmente con etiquetas (`TECH` y `MEDIA`), íconos y comportamientos propios:

```mermaid
flowchart TD
    DB["Base de Datos DevSnippets"] --> T1["Títulos Técnicos (TECH)"]
    DB --> T2["Títulos Biblioteca / Media (MEDIA)"]
    DB --> TAGS["Tags Globales Reutilizables (8 colores)"]

    T1 --> CAT["Categorías (8 colores distintivos)"]
    CAT --> SUB["Subtítulos (Principal ⭐ / Secundario ↳ con enlaces cruzados)"]
    SUB --> SNIP["Snippets (Favorito, Portada AVIF, Multi-Bloque: Código / Texto)"]

    T2 --> COL["Colecciones (Ej: Sagas, Series, Grupos)"]
    COL --> CARD["Fichas Visuales (Subtipos: Episódico, Juego, General)"]
    TAGS -.-> CARD
```

### A. Rama Técnica (`TECH`) — 4 Niveles de Profundidad
1. **Título Técnico:** Agrupación de más alto nivel (ej. *JavaScript*, *Python*, *Docker*, *Arquitectura*). Muestra un contador total de snippets contenidos.
2. **Categorías:** Subdivisiones temáticas dentro de un título (ej. *Backend*, *Base de Datos*, *Utilidades*).
   * Cada categoría posee un **color distintivo** a elegir entre **8 tonos** (`blue`, `green`, `red`, `purple`, `yellow`, `cyan`, `orange`, `gray`), reflejado en bordes, insignias y puntos del menú lateral.
3. **Subtítulos (con Relaciones Cruzadas):** Agrupaciones específicas dentro de una categoría. Cuentan con una clasificación avanzada:
   * **Subtítulo Principal (⭐):** Nodo temático independiente.
   * **Subtítulo Secundario (↳):** Puede asociarse a **uno o múltiples subtítulos principales** pertenecientes a cualquier categoría o título técnico. En la vista muestra un bloque colapsable **"Asociaciones (N)"** con botones directos que navegan suavemente hasta el subtítulo relacionado y lo resaltan con un efecto visual de pulso.
4. **Snippets (Tarjetas Técnicas):** Unidad mínima de conocimiento. Incluye:
   * **Título** y **descripción breve**.
   * **Marcador de Favorito (⭐)** con cambio rápido en un clic.
   * **Imagen de referencia opcional** (miniatura optimizada con clic para ampliar en visor Lightbox).
   * **Sistema Multi-Bloque:** Un mismo snippet puede contener **múltiples bloques ordenados**, donde cada bloque puede ser:
     * **Bloque de Código (`code`):** Incluye título propio del bloque, numeración automática de líneas, resaltado de sintaxis, botón de **copiado rápido** y botón para **contraer/expandir** (cuyo estado queda guardado).
     * **Bloque de Texto (`text`):** Para notas explicativas, comandos descritos o documentación complementaria, también con título propio, copiado rápido y contracción individual.

### B. Rama Biblioteca / Media (`MEDIA`) — 3 Niveles de Profundidad
1. **Título Media:** Contenedor principal de una biblioteca visual (ej. *Anime*, *Videojuegos*, *Películas*, *Referencias de Diseño*). Muestra el contador total de fichas.
2. **Colecciones:** Agrupaciones internas tipo saga o carpeta (ej. *Monogatari Series*, *Zelda*, *Proyectos 2026*), desplegables con cuadrícula de tarjetas.
3. **Fichas / Cards Visuales:** Tarjetas con portada en cuadrícula que muestran título, metadatos clave, extracto de sinopsis, hasta 3 etiquetas visibles y una insignia de estado. Al hacer clic, abren un **modal de solo lectura** con toda la información detallada.
   * **Subtipos Adaptativos de Ficha** (ajustan automáticamente los campos visibles tanto en edición como en lectura):
     * **🎬 Episódico (Anime, Serie):** Estudio/Autor, Temporadas y Capítulos.
     * **🎮 Juego:** Desarrollador, Plataforma, Horas Jugadas y Progreso.
     * **📦 General:** Autor/Estudio (formato limpio adaptable a libros, cursos, assets, etc.).
   * **7 Estados de Seguimiento:** `Sin estado`, `Pendiente`, `Viendo`, `Jugando`, `Completado`, `En pausa` y `Abandonado`.
   * **Metadatos Completos:** Portada HD, Título, Título Alternativo (p. ej. nombre original o en otro idioma), Año, Sinopsis, Notas personales, **Enlaces externos ilimitados** (etiqueta + URL), **Campos personalizados ilimitados** (pares clave-valor libres) y **Etiquetas globales**.

### C. Sistema Global de Tags (Etiquetas)
* Almacenadas de forma centralizada en la raíz de la base de datos para ser reutilizadas en cualquier ficha Media.
* Soportan **8 colores** personalizables.
* **Gestión inline directa desde el editor:** Permite crear nuevas etiquetas con `Enter`, editar su nombre y color en caliente (actualizando automáticamente todas las fichas que las usan) y eliminarlas globalmente con limpieza automática de referencias en cascada.

---

## 4. Funcionalidades Principales Implementadas

### Navegación y Visualización
* **Panel Lateral (Sidebar) Inteligente y Colapsable:**
  * Muestra el árbol completo de navegación para ambos tipos de contenido (categorías con punto de color y conteo de snippets para `TECH`; colecciones y listado directo de fichas para `MEDIA`).
  * Recuerda automáticamente si el panel está oculto y qué ramas dejó expandidas el usuario entre sesiones.
  * Al hacer clic en un nodo técnico, despliega sus contenedores padres y realiza un desplazamiento suave (*smooth scroll*). Al hacer clic en una ficha Media, navega a su colección y abre directamente su editor lateral.
* **Barra de Estadísticas en Tiempo Real:**
  * Ubicada en la cabecera, separa claramente los indicadores mediante cápsulas visuales en dos bloques: **TECH** (*Técnicos, Categorías, Subtítulos, Snippets*) y **MEDIA** (*Media, Colecciones, Fichas*).
* **Acordeones Persistentes:**
  * Cada título, categoría, subtítulo y colección funciona como un acordeón desplegable cuyo estado abierto/cerrado se recuerda al reiniciar la aplicación.
  * Incluye una "guardia de eventos" para que interactuar con botones o campos de texto dentro de las cabeceras nunca abra o cierre accidentalmente el acordeón.
* **Modos de Visor Especializados:**
  * **Visor de Ficha Media (`ViewMedia`):** Modal de solo lectura a dos columnas (portada completa a la izquierda + ficha técnica detallada, enlaces clicables, sinopsis y notas a la derecha), cerrable con `Esc` o clic exterior.
  * **Visor Lightbox de Imágenes:** Permite ampliar al 90% de la pantalla la imagen de portada de cualquier snippet técnico.
  * **Galería Técnica (`Galería Tech`):** Botón dedicado en la cabecera que reúne en una cuadrícula visual todas las imágenes guardadas en snippets técnicos, con contador, vista previa ampliada con título/descripción y navegación por teclado (`←`, `→` y `Esc`).
* **Temas Oscuro y Claro:**
  * Alternancia en un clic con persistencia local. En modo claro, los bloques de código mantienen un fondo oscuro de alto contraste para preservar la legibilidad del resaltado de sintaxis.

### Búsqueda y Filtros
* **Filtro Rápido por Tipo:** Selector segmentado en la cabecera con 3 vistas inmediatas: **`Todos`**, **`Media`** y **`Tech`**.
* **Buscador Global Instantáneo:**
  * Filtra en tiempo real mientras el usuario escribe, combinándose con el filtro de tipo activo.
  * **En contenido Técnico busca en:** nombre de título, nombre y color de categoría, nombre de subtítulo, título del snippet, descripción, títulos de cada bloque y contenido completo de código o texto.
  * **En contenido Media busca en:** nombre de título, nombre de colección, título de ficha, título alternativo, sinopsis, estudio/desarrollador, estado y nombres de todos sus tags asignados.
  * **Auto-expansión inteligente:** Abre automáticamente las carpetas donde existen coincidencias para mostrar los resultados de inmediato y oculta las ramas sin coincidencias.

### Creación, Edición y Organización
* **Edición Contextual sin Fricción:**
  * **Modal de Nuevo Título:** Permite elegir entre crear una estructura *Técnica* o *Biblioteca / Media*.
  * **Edición Inline (`TECH` y Colecciones):** Títulos, categorías, subtítulos, asociaciones y snippets se editan en el mismo lugar donde viven. Los bloques de texto se auto-ajustan en altura al escribir y admiten guardado rápido con `Ctrl + Enter` (`Cmd + Enter`).
  * **Drawer Lateral Deslizable (`MEDIA`):** Las fichas multimedia se editan en un panel lateral amplio desde la derecha que permite gestionar portada, metadatos adaptativos, enlaces, tags y campos personalizados sin abandonar la vista principal.
* **Sistema de Borradores (Staging / `Drafts`):**
  * Mientras se edita un snippet o ficha Media (especialmente al subir o cambiar una imagen), los cambios se resguardan en un búfer temporal con una insignia visual **"Pendiente"** hasta que el usuario pulsa *Guardar*, protegiendo el trabajo en curso y evitando modificaciones parciales accidentales.
* **Arrastrar y Soltar (Drag & Drop) Multinivel:**
  * Reordenamiento de **Títulos principales**, **Categorías**, **Subtítulos**, **Colecciones**, **Snippets** y **Fichas Media**.
  * **Movimiento entre contenedores:** Permite arrastrar un snippet desde un subtítulo hacia otro subtítulo distinto, y arrastrar una ficha Media desde una colección hacia otra colección, actualizando contadores y sidebar al instante.
  * **Protección visual:** Al arrastrar títulos o colecciones abiertos, se colapsan temporalmente durante el arrastre y recuperan su estado al soltarlos.
* **Copiado en Un Clic:**
  * Cada bloque de código o texto tiene su botón individual de copiado al portapapeles con confirmación visual inmediata (`✓ Copiado`) y mecanismo de respaldo en caso de restricciones del sistema.
* **Historial Deshacer / Rehacer (`Undo / Redo`) y Notificaciones Toast:**
  * Historial de hasta **30 acciones consecutivas** con soporte para `Ctrl + Z` (Deshacer) y `Ctrl + Shift + Z` (Rehacer).
  * Al eliminar elementos (previa confirmación de seguridad), aparece una notificación flotante (*Toast*) durante 5 segundos con botón directo **"Deshacer"** para recuperación inmediata.

---

## 5. Persistencia, Almacenamiento y Exportación / Importación

### ¿Qué se guarda y dónde?
En modo escritorio (Tauri), la aplicación crea y gestiona automáticamente la carpeta `Documentos/DevSnippets/` con la siguiente estructura limpia y portátil:

```text
Documentos/DevSnippets/
├── snippets.json                     # Base de datos completa (títulos, jerarquías, bloques, metadatos y tags)
└── attachments/
    ├── media/
    │   ├── <id>_<timestamp>.avif     # Portadas HD de fichas Media (máx. 4K)
    │   └── thumb/
    │       └── <id>_<timestamp>_thumb.avif   # Miniaturas rápidas (512px)
    └── technical/
        ├── <id>_<timestamp>.avif     # Imágenes HD de snippets técnicos (máx. 4K)
        └── thumb/
            └── <id>_<timestamp>_thumb.avif   # Miniaturas rápidas (256px)
```

* **Qué guarda `snippets.json`:** Estructura v2 (`{ "titles": [...], "tags": [...] }`) legible y estandarizada. Las imágenes **no se incrustan como texto pesado** dentro del JSON, sino únicamente como rutas relativas (ej. `attachments/media/xxx.avif`), manteniendo el archivo de datos liviano y veloz.
* **Qué se guarda en preferencias de interfaz (`localStorage`):** Tema elegido (oscuro/claro), estado colapsado del sidebar, ramas expandidas del sidebar, acordeones abiertos del área de trabajo y borradores temporales de edición.
* **Guardado automático y guardado manual:** Toda operación de creación, edición o reordenamiento guarda automáticamente los cambios en disco. Adicionalmente, el botón **"Guardar"** en la barra superior realiza un guardado explícito acompañado de una **limpieza general de imágenes huérfanas** en disco.

### Exportación e Importación (Respaldo y Portabilidad)
* **Exportar JSON:** Desde el menú de opciones (engrane superior), genera y descarga un respaldo instantáneo con fecha automática: `dev-snippets-YYYY-MM-DD.json`.
* **Importar JSON:** Permite cargar un archivo `.json` externo para restaurar o transferir una biblioteca:
  * Registra automáticamente el estado anterior en la pila de **Deshacer** (si el usuario se equivoca, puede revertir con `Ctrl+Z`).
  * Incluye **motor de migración automática de versiones**: convierte automáticamente archivos antiguos en formato v1 (array raíz), estructuras heredadas sin categorías (`subcategories` → categoría *General*) y bibliotecas migradas desde versiones anteriores (`snippetsDBUltra`).

> [!IMPORTANT]
> **Consideración de respaldo completo:** El archivo `dev-snippets-YYYY-MM-DD.json` exporta toda la estructura de datos y texto, pero referencia las imágenes mediante rutas relativas. Para trasladar una biblioteca **incluyendo sus imágenes** a otro equipo, se debe respaldar el archivo JSON junto con la carpeta `Documentos/DevSnippets/attachments/`.

---

## 6. Optimizaciones Aplicadas (Ingeniería de Rendimiento y Calidad)

Este es uno de los mayores diferenciadores técnicos del proyecto para destacar frente al cliente final: cada cuello de botella típico de bibliotecas grandes ha sido atendido con soluciones de ingeniería concretas.

### 1. Compresión Nativa a Formato AVIF en Rust (Máxima Calidad, Mínimo Espacio)
* Cada vez que el usuario adjunta una imagen (`PNG`, `JPG`, `JPEG`, `WebP` o `AVIF`), el motor nativo en **Rust (`ravif`)** la procesa automáticamente:
  * **Versión HD:** Limita resoluciones extremas a un techo profesional **4K (`3840 × 2160 px`)** usando interpolación de alta fidelidad **Lanczos3** y la codifica en **AVIF** (calidad `75`, velocidad `10`). Esto reduce drásticamente el espacio en disco (frecuentemente entre un **50% y 80% menos** que PNG/JPEG equivalentes) preservando una excelente nitidez visual.
  * **Miniatura dedicada:** Genera simultáneamente una versión miniatura en **AVIF** (calidad `60`, Lanczos3): **`512 px`** para portadas Media y **`256 px`** para miniaturas de snippets técnicos. Así, las cuadrículas nunca cargan archivos 4K en memoria; solo se carga la imagen HD al abrir el visor de detalle o Lightbox.
  * **Fallback inteligente:** Si por alguna razón una miniatura no existiera, la interfaz recurre automáticamente a la imagen original sin mostrar íconos rotos.

### 2. Procesamiento Multihilo sin Congelamiento ("0ms UI Freeze") + Progreso en Vivo
* Toda la decodificación y codificación AVIF se delega a un hilo separado de Rust (`spawn_blocking`), evitando que la interfaz se congele incluso al importar imágenes pesadas de varios megabytes.
* Durante la conversión, el backend emite eventos de progreso en tiempo real (`10% Iniciando` → `30% Decodificando` → `60% Convirtiendo HD AVIF` → `85% Convirtiendo miniatura` → `100% Finalizado`) que se muestran directamente sobre la vista previa de la imagen.

### 3. Carga Directa desde Disco mediante Protocolo Nativo (`asset://`)
* En lugar de convertir imágenes a Base64 (lo que infla el JSON en un +33% y satura la memoria RAM), Tauri sirve los archivos físicos directamente desde disco mediante URLs seguras del protocolo `asset`.

### 4. Resaltado de Sintaxis Bajo Demanda (`IntersectionObserver`)
* En bibliotecas con decenas o cientos de snippets, resaltar todo el código al iniciar ralentizaría la apertura. DevSnippets observa los bloques de código con `IntersectionObserver` (`rootMargin: 200px`) y aplica Highlight.js **únicamente cuando el bloque se acerca al área visible**.

### 5. Galería Técnica de Alto Rendimiento (Caché + Lotes + Lazy Loading)
* El índice de imágenes técnicas se pre-calcula al arrancar la aplicación y solo se refresca cuando una edición afecta portadas, logrando una **apertura instantánea**.
* El renderizado de tarjetas se divide en **lotes de 20 elementos por frame** (`requestAnimationFrame` + `DocumentFragment`) combinado con carga diferida (`IntersectionObserver`, margen `250px`), manteniendo 60 FPS fluidos incluso con cientos de capturas.

### 6. Búsqueda en Tiempo Real sin Recálculos de Diseño (Zero-Reflow)
* Cada categoría, subtítulo, snippet y ficha pre-calcula su índice de texto buscable en un atributo `data-search`. Al teclear en el buscador no se lee `innerText` del DOM, eliminando tirones y recálculos costosos del navegador.

### 7. Limpieza Inteligente y Diferida de Archivos Huérfanos
* **Protección por conteo de referencias:** Antes de borrar físicamente una imagen del disco (junto con su miniatura), el sistema verifica que ninguna otra ficha o snippet siga utilizándola.
* **Limpieza diferida:** El escaneo completo del directorio de adjuntos para eliminar archivos huérfanos no se ejecuta en cada edición rápida, sino únicamente en el **Guardado Manual**, manteniendo ágiles todas las operaciones cotidianas.

### 8. Micro-Optimizaciones de Memoria y Complejidad Algorítmica
* **Resolución de tags en tiempo constante $O(1)$:** Al renderizar colecciones Media, se construye un `Map` de etiquetas en lugar de búsquedas lineales repetitivas por cada ficha.
* **Cero fugas de memoria al re-renderizar:** Antes de reconstruir la vista, se destruyen las instancias activas de `SortableJS` y se desconectan los observadores de intersección.
* **Estadísticas y Sidebar optimizados:** Las métricas de la barra superior se calculan en un solo recorrido durante el render sin volver a consultar el DOM; el estado activo del menú lateral actualiza únicamente la referencia previa en lugar de recorrer todo el árbol.

---

## 7. Puntos Clave Adicionales y Recomendaciones (Lo que También Conviene Saber)

Además de todo lo implementado y funcionando hoy, el análisis técnico del proyecto revela información valiosa para la toma de decisiones, mantenimiento y hoja de ruta:

### A. Preparación para Crecimiento Futuro
* **Arquitectura lista para SQLite:** Tanto el esquema de datos (`schema.js`) como la capa de persistencia (`storage.js`) están desacoplados con el objetivo documentado de migrar en el futuro de JSON a **SQLite (`tauri-plugin-sql`)** si los usuarios alcanzan miles de registros y requieren consultas aún más complejas.
* **Motor de migración de imágenes antiguas a AVIF ya construido:** El backend en Rust ya cuenta con el comando `convert_existing_image` y el frontend contiene la lógica `migrateImagesToAvif()` para convertir masivamente imágenes heredadas (`.jpg`, `.png`, `.webp`) al nuevo estándar `.avif` eliminando los archivos obsoletos.
* **Scripts de auditoría incluidos:** El proyecto cuenta con utilidades de soporte en Node.js (`scripts/watch-snippets.js` y `scripts/watch-attachments.js`) que permiten monitorear en vivo altas, movimientos y eliminaciones en disco durante pruebas de calidad.

### B. Oportunidades de Mejora Rápida (Quick Wins Detectados)
Estos pequeños detalles fueron observados en el estado actual y representan mejoras de alto impacto y bajo esfuerzo para próximas iteraciones:

1. **Exponer la migración AVIF en la interfaz:** La lógica de migración de imágenes antiguas a AVIF ya existe en el código, pero actualmente no está conectada a un botón visible en el menú de opciones. Agregar esa opción facilitaría la actualización a usuarios con bibliotecas previas.
2. **Filtros avanzados complementarios:** Hoy existe filtro visual por tipo (`Todos / Media / Tech`) y búsqueda textual en todos los campos. Añadir filtros directos por **Favoritos (⭐)** en snippets, o por **Etiqueta (Tag)** y **Estado** clicables en Media, multiplicaría la agilidad de consulta.
3. **Empaquetado completo de respaldo (Exportar `.zip`):** Complementar "Exportar JSON" con una opción de "Exportar Copia Completa (.zip)" que incluya tanto `snippets.json` como la carpeta `attachments/` resolvería la portabilidad de extremo a extremo para el cliente final.
4. **Pulido menor de estado `"Jugando"`:** El estado *Jugando* ya está disponible en el selector de fichas Media, pero aún carece de un color distintivo propio en la etiqueta visual de la tarjeta (actualmente se muestra con el estilo neutro por defecto).
5. **Higiene y endurecimiento técnico antes de distribución masiva:**
   * **Unificar carpetas fuente:** Actualmente Tauri compila desde `dist/`, mientras que existe una carpeta `src/` con copias anteriores de algunos scripts; limpiar o unificar esa duplicidad evitará confusiones en mantenimiento futuro.
   * **Hardening de seguridad y multiplataforma:** Definir una política `CSP` específica y acotar el alcance del protocolo `asset` a la carpeta `Documentos/DevSnippets` (actualmente abierto con `**`), además de normalizar separadores de ruta si se planea distribuir la versión para macOS/Linux.

---

## 8. Síntesis para Presentación al Cliente

| Dimensión | Estado Actual (v1.9.8) |
| :--- | :--- |
| **Tipo de Software** | Aplicación de escritorio nativa 100% offline (Windows x64 con instalador NSIS de ~3.59 MB) |
| **Estructuras Soportadas** | Dual: **Técnico** (4 niveles + bloques múltiples + relaciones cruzadas) y **Media** (3 niveles + 3 subtipos adaptativos + tags globales) |
| **Gestión Visual** | Compresión automática nativa a **AVIF** (HD 4K + miniaturas), Galería Tech dedicada, Lightbox y visor de fichas |
| **Productividad** | Búsqueda global en tiempo real, filtros por tipo, Drag & Drop entre contenedores, borrador seguro, Undo/Redo (30 niveles), Dark/Light mode |
| **Portabilidad de Datos** | Almacenamiento local transparente en JSON + carpeta `attachments`, con Exportación/Importación JSON y migración automática de versiones |
