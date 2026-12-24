use std::fs;
use std::path::Path;
use std::process::Command;

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct FileMetadataDto {
    pub parent_dir: String,
    pub file_name: String,
    pub extension: String,
    pub size_bytes: u64,
}

/// Normalizes a Windows path by stripping any `\\?\` / `//?/` verbatim prefix
/// and converting all `/` separators to `\`.
pub fn normalize_windows_path(raw_path: &str) -> String {
    let trimmed = raw_path.trim();
    let without_prefix = trimmed
        .strip_prefix(r"\\?\")
        .or_else(|| trimmed.strip_prefix("//?/"))
        .unwrap_or(trimmed);
    without_prefix.replace('/', r"\")
}

/// Formats the raw argument passed to `explorer.exe` via `CommandExt::raw_arg`
/// so paths containing spaces or mixed slashes are properly selected without
/// wrapping `/select,` inside quotes.
pub fn format_windows_select_arg(raw_path: &str) -> String {
    let win_path = normalize_windows_path(raw_path);
    format!("/select,\"{}\"", win_path)
}

#[cfg(target_os = "windows")]
fn canonical_windows_path(target: &Path) -> String {
    let resolved = fs::canonicalize(target).unwrap_or_else(|_| target.to_path_buf());
    normalize_windows_path(&resolved.to_string_lossy())
}

/// Reveals a file or directory in the native OS file manager.
/// - Windows: `explorer /select,"<path>"` via `raw_arg` for files, `explorer <dir>` for folders,
///   falling back to parent folder if the file is missing but its parent exists.
/// - Linux: opens the target/parent directory with `xdg-open`.
pub fn reveal_in_file_manager(path: &str) -> Result<(), String> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return Err("La ruta no puede estar vacía".into());
    }

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;

        let win_path = normalize_windows_path(trimmed);
        let target = Path::new(&win_path);

        if target.exists() {
            let resolved = canonical_windows_path(target);
            if target.is_file() {
                Command::new("explorer")
                    .raw_arg(format_windows_select_arg(&resolved))
                    .spawn()
                    .map_err(|e| format!("No se pudo abrir el Explorador de Windows: {}", e))?;
            } else {
                Command::new("explorer")
                    .arg(&resolved)
                    .spawn()
                    .map_err(|e| format!("No se pudo abrir la carpeta en Windows: {}", e))?;
            }
            return Ok(());
        }

        if let Some(parent) = target.parent().filter(|p| p.is_dir()) {
            let resolved_parent = canonical_windows_path(parent);
            Command::new("explorer")
                .arg(&resolved_parent)
                .spawn()
                .map_err(|e| format!("No se pudo abrir la carpeta padre en Windows: {}", e))?;
            return Ok(());
        }

        Err(format!(
            "No se encontró el archivo ni su carpeta padre en disco: {}",
            win_path
        ))
    }

    #[cfg(target_os = "linux")]
    {
        let target = Path::new(trimmed);
        let dir_to_open = if target.is_dir() {
            target
        } else if let Some(parent) = target.parent().filter(|p| p.is_dir()) {
            parent
        } else {
            return Err(format!(
                "No se encontró el archivo ni su carpeta padre en disco: {}",
                trimmed
            ));
        };

        Command::new("xdg-open")
            .arg(dir_to_open)
            .spawn()
            .map_err(|e| format!("No se pudo abrir el gestor de archivos con xdg-open: {}", e))?;
        Ok(())
    }

    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        Err("Sistema operativo no soportado para revelar archivos".into())
    }
}

/// Opens a directory directly in the native OS file manager.
pub fn open_directory_in_file_manager(dir: &Path) -> Result<(), String> {
    if !dir.exists() {
        return Err(format!("El directorio no existe: {}", dir.display()));
    }

    #[cfg(target_os = "windows")]
    {
        let clean_path = canonical_windows_path(dir);
        Command::new("explorer")
            .arg(clean_path)
            .spawn()
            .map_err(|e| format!("No se pudo abrir el directorio en Windows: {}", e))?;
        Ok(())
    }

    #[cfg(target_os = "linux")]
    {
        Command::new("xdg-open")
            .arg(dir)
            .spawn()
            .map_err(|e| format!("No se pudo abrir el directorio con xdg-open: {}", e))?;
        Ok(())
    }

    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        Err("Sistema operativo no soportado para abrir directorios".into())
    }
}

/// Safely opens an external HTTP(S) URL in the OS default browser without shell injection.
pub fn open_external_url(url: &str) -> Result<(), String> {
    let trimmed = url.trim();
    let lower = trimmed.to_ascii_lowercase();
    if !(lower.starts_with("http://") || lower.starts_with("https://")) {
        return Err("Solo se permiten enlaces seguros con protocolo http:// o https://".into());
    }
    if trimmed.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err("La URL contiene espacios o caracteres de control inválidos".into());
    }

    #[cfg(target_os = "windows")]
    {
        Command::new("explorer")
            .arg(trimmed)
            .spawn()
            .map_err(|e| format!("No se pudo abrir el enlace en Windows: {}", e))?;
        Ok(())
    }

    #[cfg(target_os = "linux")]
    {
        Command::new("xdg-open")
            .arg(trimmed)
            .spawn()
            .map_err(|e| format!("No se pudo abrir el enlace con xdg-open: {}", e))?;
        Ok(())
    }

    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        Err("Sistema operativo no soportado para abrir enlaces externos".into())
    }
}

/// Inspects basic filesystem metadata for a path without reading its contents.
pub fn inspect_file_metadata(path: &str) -> Result<FileMetadataDto, String> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return Err("La ruta no puede estar vacía".into());
    }

    let target = Path::new(trimmed);
    let metadata = fs::metadata(target)
        .map_err(|e| format!("No se pudieron leer los metadatos de '{}': {}", trimmed, e))?;

    let parent_dir = target
        .parent()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default();

    let file_name = target
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();

    let extension = target
        .extension()
        .map(|ext| format!(".{}", ext.to_string_lossy().to_lowercase()))
        .unwrap_or_default();

    Ok(FileMetadataDto {
        parent_dir,
        file_name,
        extension,
        size_bytes: metadata.len(),
    })
}
