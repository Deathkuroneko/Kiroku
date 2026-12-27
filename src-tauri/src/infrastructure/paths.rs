use std::fs;
use std::path::{Component, Path, PathBuf};
use tauri::{AppHandle, Manager};

pub const ATTACHMENTS_DIR: &str = "attachments";
pub const THUMB_DIR: &str = "thumb";

/// Supported attachment categories inside `<app_data_dir>/attachments/`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttachmentCategory {
    Tech,
    Media,
    Vault,
    Notes,
}

impl AttachmentCategory {
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "tech" => Ok(Self::Tech),
            "media" => Ok(Self::Media),
            "vault" => Ok(Self::Vault),
            "notes" => Ok(Self::Notes),
            other => Err(format!(
                "Categoría de adjunto inválida '{}'. Valores permitidos: tech, media, vault, notes.",
                other
            )),
        }
    }

    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Tech => "tech",
            Self::Media => "media",
            Self::Vault => "vault",
            Self::Notes => "notes",
        }
    }

    /// Target maximum dimension (in pixels) for generated AVIF thumbnails.
    /// Visual covers (`media`, `vault`, `notes`) use 512px; technical snippets (`tech`) use 256px.
    pub const fn thumb_max_size(&self) -> u32 {
        match self {
            Self::Tech => 256,
            Self::Media | Self::Vault | Self::Notes => 512,
        }
    }

    pub const ALL: [Self; 4] = [Self::Tech, Self::Media, Self::Vault, Self::Notes];
}

/// Resolves and ensures the platform-specific application data directory (`app_data_dir`).
/// In debug builds (`npm run tauri dev`), isolates data inside `<app_data_dir>/dev` so
/// development never touches the installed production database or attachments.
pub fn app_data_root(app: &AppHandle) -> Result<PathBuf, String> {
    #[allow(unused_mut)]
    let mut dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("No se pudo resolver app_data_dir: {}", e))?;

    #[cfg(debug_assertions)]
    {
        dir = dir.join("dev");
    }

    fs::create_dir_all(&dir)
        .map_err(|e| format!("No se pudo crear el directorio de datos de la app: {}", e))?;

    Ok(dir)
}

/// Resolves and ensures `<app_data_dir>/attachments/<category>`.
pub fn category_attachments_dir(
    app: &AppHandle,
    category: AttachmentCategory,
) -> Result<PathBuf, String> {
    let dir = app_data_root(app)?
        .join(ATTACHMENTS_DIR)
        .join(category.as_str());

    fs::create_dir_all(&dir)
        .map_err(|e| format!("No se pudo crear el directorio de adjuntos: {}", e))?;

    Ok(dir)
}

/// Resolves and ensures `<app_data_dir>/attachments/<category>/thumb`.
pub fn category_thumbs_dir(
    app: &AppHandle,
    category: AttachmentCategory,
) -> Result<PathBuf, String> {
    let dir = category_attachments_dir(app, category)?.join(THUMB_DIR);

    fs::create_dir_all(&dir)
        .map_err(|e| format!("No se pudo crear el directorio de miniaturas: {}", e))?;

    Ok(dir)
}

/// Pre-creates the full `attachments/{tech,media,vault}/thumb` directory tree on startup.
pub fn ensure_attachment_directories(app: &AppHandle) -> Result<(), String> {
    for category in AttachmentCategory::ALL {
        let _ = category_thumbs_dir(app, category)?;
    }
    Ok(())
}

/// Normalizes a relative path to portable forward-slash (`/`) format, stripping
/// leading slashes/current-dir markers and rejecting parent traversal (`..`).
pub fn normalize_relative_path(path: &Path) -> Result<String, String> {
    let mut parts: Vec<String> = Vec::new();

    for component in path.components() {
        match component {
            Component::Normal(seg) => {
                let text = seg.to_string_lossy();
                for sub in text.split(['/', '\\']) {
                    if !sub.is_empty() && sub != "." {
                        if sub == ".." {
                            return Err("La ruta relativa no puede contener '..'".into());
                        }
                        parts.push(sub.to_string());
                    }
                }
            }
            Component::CurDir => {}
            Component::ParentDir => {
                return Err("La ruta relativa no puede contener '..'".into());
            }
            Component::RootDir | Component::Prefix(_) => {
                return Err("Se esperaba una ruta relativa, no absoluta".into());
            }
        }
    }

    Ok(parts.join("/"))
}

/// Safely resolves a normalized relative path inside `<app_data_dir>`.
#[allow(dead_code)]
pub fn resolve_in_app_data(app: &AppHandle, relative_path: &str) -> Result<PathBuf, String> {
    let normalized = normalize_relative_path(Path::new(relative_path))?;
    let mut full = app_data_root(app)?;
    for segment in normalized.split('/') {
        if !segment.is_empty() {
            full.push(segment);
        }
    }
    Ok(full)
}
