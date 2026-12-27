mod avif_passthrough;

use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};

use image::imageops::FilterType;
use image::{GenericImageView, ImageReader};
use rgb::FromSlice;
use serde::Serialize;
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Emitter};

use self::avif_passthrough::{
    extract_avif_dimensions, find_sibling_avif_thumb, is_avif_bytes, is_avif_path,
    write_file_atomic,
};
use crate::infrastructure::paths::{
    app_data_root, normalize_relative_path, AttachmentCategory, ATTACHMENTS_DIR, THUMB_DIR,
};

pub const IMAGE_PROGRESS_EVENT: &str = "image-progress";

const MAX_HD_WIDTH: u32 = 3840;
const MAX_HD_HEIGHT: u32 = 2160;
const HD_AVIF_QUALITY: f32 = 75.0;
const THUMB_AVIF_QUALITY: f32 = 60.0;
const AVIF_SPEED: u8 = 10;

#[derive(Debug, Clone, Serialize)]
pub struct ImageProgressPayload {
    pub job_id: String,
    pub category: String,
    pub status: String,
    pub progress: u8,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProcessedImageDto {
    pub sha256_hash: String,
    pub relative_path: String,
    pub thumb_path: String,
    pub width: u32,
    pub height: u32,
    pub size_bytes: u64,
}

fn emit_progress(
    app: Option<&AppHandle>,
    job_id: &str,
    category: AttachmentCategory,
    status: &str,
    progress: u8,
) {
    if let Some(handle) = app {
        let _ = handle.emit(
            IMAGE_PROGRESS_EVENT,
            ImageProgressPayload {
                job_id: job_id.to_string(),
                category: category.as_str().to_string(),
                status: status.to_string(),
                progress,
            },
        );
    }
}

fn default_job_id() -> String {
    let millis = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    format!("img_{}", millis)
}

fn compute_sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

fn clamp_dimensions_4k(width: u32, height: u32) -> (u32, u32) {
    if width <= MAX_HD_WIDTH && height <= MAX_HD_HEIGHT {
        return (width, height);
    }
    let ratio = f64::min(
        MAX_HD_WIDTH as f64 / width as f64,
        MAX_HD_HEIGHT as f64 / height as f64,
    );
    (
        ((width as f64 * ratio).round() as u32).max(1),
        ((height as f64 * ratio).round() as u32).max(1),
    )
}

fn encode_rgba_to_avif(
    rgba_raw: &[u8],
    width: u32,
    height: u32,
    quality: f32,
) -> Result<Vec<u8>, String> {
    let rgba_slice: &[rgb::RGBA8] = rgba_raw.as_rgba();
    let ravif_img = ravif::Img::new(rgba_slice, width as usize, height as usize);

    ravif::Encoder::new()
        .with_quality(quality)
        .with_speed(AVIF_SPEED)
        .encode_rgba(ravif_img)
        .map(|enc| enc.avif_file)
        .map_err(|e| format!("Error codificando AVIF: {}", e))
}

fn ensure_category_dirs(data_dir: &Path, category: AttachmentCategory) -> Result<(PathBuf, PathBuf), String> {
    let attach_dir = data_dir.join(ATTACHMENTS_DIR).join(category.as_str());
    let thumb_dir = attach_dir.join(THUMB_DIR);
    fs::create_dir_all(&thumb_dir)
        .map_err(|e| format!("No se pudo crear directorio de adjuntos: {}", e))?;
    Ok((attach_dir, thumb_dir))
}

fn build_relative_paths(
    category: AttachmentCategory,
    orig_name: &str,
    thumb_name: &str,
) -> Result<(String, String), String> {
    let relative_path = normalize_relative_path(
        &Path::new(ATTACHMENTS_DIR)
            .join(category.as_str())
            .join(orig_name),
    )?;
    let thumb_path = normalize_relative_path(
        &Path::new(ATTACHMENTS_DIR)
            .join(category.as_str())
            .join(THUMB_DIR)
            .join(thumb_name),
    )?;
    Ok((relative_path, thumb_path))
}

/// Copies an already-encoded `.avif` directly (without decoding or re-encoding),
/// preserving a sibling AVIF thumbnail if present or mirroring the original bytes.
fn store_existing_avif_blocking(
    app: Option<&AppHandle>,
    data_dir: &Path,
    bytes: &[u8],
    sibling_thumb: Option<&Path>,
    category: AttachmentCategory,
    job_id: &str,
) -> Result<ProcessedImageDto, String> {
    emit_progress(app, job_id, category, "Calculando huella SHA-256...", 15);
    let sha256_hash = compute_sha256_hex(bytes);
    let (attach_dir, thumb_dir) = ensure_category_dirs(data_dir, category)?;

    let orig_name = format!("{}.avif", sha256_hash);
    let thumb_name = format!("{}_thumb.avif", sha256_hash);
    let dest_path = attach_dir.join(&orig_name);
    let thumb_dest_path = thumb_dir.join(&thumb_name);
    let (relative_path, thumb_path) = build_relative_paths(category, &orig_name, &thumb_name)?;

    let (width, height) = extract_avif_dimensions(bytes).unwrap_or((0, 0));

    emit_progress(app, job_id, category, "Copiando AVIF sin recodificar...", 55);
    if !dest_path.exists() {
        write_file_atomic(&dest_path, bytes)?;
    }

    emit_progress(app, job_id, category, "Vinculando miniatura AVIF...", 85);
    if !thumb_dest_path.exists() {
        if let Some(thumb_src) = sibling_thumb.filter(|p| p.exists()) {
            let thumb_bytes = fs::read(thumb_src).map_err(|e| {
                format!("Error leyendo miniatura AVIF '{}': {}", thumb_src.display(), e)
            })?;
            write_file_atomic(&thumb_dest_path, &thumb_bytes)?;
        } else {
            write_file_atomic(&thumb_dest_path, bytes)?;
        }
    }

    let size_bytes = fs::metadata(&dest_path)
        .map(|m| m.len())
        .unwrap_or(bytes.len() as u64);

    emit_progress(app, job_id, category, "AVIF vinculado directamente", 100);
    Ok(ProcessedImageDto {
        sha256_hash,
        relative_path,
        thumb_path,
        width,
        height,
        size_bytes,
    })
}

fn process_bytes_into_dir_blocking(
    app: Option<&AppHandle>,
    data_dir: &Path,
    bytes: Vec<u8>,
    source_hint: Option<&Path>,
    explicit_thumb: Option<&Path>,
    category: AttachmentCategory,
    job_id: &str,
) -> Result<ProcessedImageDto, String> {
    if bytes.is_empty() {
        return Err("Los bytes de la imagen están vacíos".into());
    }

    let already_avif =
        source_hint.map(is_avif_path).unwrap_or(false) || is_avif_bytes(&bytes);
    if already_avif {
        let thumb_candidate = explicit_thumb
            .filter(|p| p.exists())
            .map(Path::to_path_buf)
            .or_else(|| source_hint.and_then(find_sibling_avif_thumb));
        return store_existing_avif_blocking(
            app,
            data_dir,
            &bytes,
            thumb_candidate.as_deref(),
            category,
            job_id,
        );
    }

    emit_progress(app, job_id, category, "Calculando huella SHA-256...", 10);
    let sha256_hash = compute_sha256_hex(&bytes);
    let (attach_dir, thumb_dir) = ensure_category_dirs(data_dir, category)?;

    let orig_name = format!("{}.avif", sha256_hash);
    let thumb_name = format!("{}_thumb.avif", sha256_hash);
    let dest_path = attach_dir.join(&orig_name);
    let thumb_dest_path = thumb_dir.join(&thumb_name);
    let (relative_path, thumb_path) = build_relative_paths(category, &orig_name, &thumb_name)?;

    if dest_path.exists() && thumb_dest_path.exists() {
        if let Ok(reader) = ImageReader::new(Cursor::new(&bytes)).with_guessed_format() {
            if let Ok((raw_w, raw_h)) = reader.into_dimensions() {
                if let Ok(meta) = fs::metadata(&dest_path) {
                    let (width, height) = clamp_dimensions_4k(raw_w, raw_h);
                    emit_progress(app, job_id, category, "Imagen ya optimizada (deduplicada)", 100);
                    return Ok(ProcessedImageDto {
                        sha256_hash,
                        relative_path,
                        thumb_path,
                        width,
                        height,
                        size_bytes: meta.len(),
                    });
                }
            }
        }
    }

    emit_progress(app, job_id, category, "Decodificando imagen...", 30);
    let mut img =
        image::load_from_memory(&bytes).map_err(|e| format!("Error decodificando imagen: {}", e))?;

    emit_progress(app, job_id, category, "Convirtiendo HD (AVIF)...", 58);
    let (mut width, mut height) = img.dimensions();
    if width > MAX_HD_WIDTH || height > MAX_HD_HEIGHT {
        img = img.resize(MAX_HD_WIDTH, MAX_HD_HEIGHT, FilterType::Lanczos3);
        let dims = img.dimensions();
        width = dims.0;
        height = dims.1;
    }

    let rgba_hd = img.to_rgba8();
    let encoded_hd = encode_rgba_to_avif(rgba_hd.as_raw(), width, height, HD_AVIF_QUALITY)?;
    let size_bytes = encoded_hd.len() as u64;
    write_file_atomic(&dest_path, &encoded_hd)?;

    emit_progress(app, job_id, category, "Generando miniatura AVIF...", 85);
    let thumb_limit = category.thumb_max_size();
    let thumb_img = if width > thumb_limit || height > thumb_limit {
        img.resize(thumb_limit, thumb_limit, FilterType::Lanczos3)
    } else {
        img
    };

    let rgba_thumb = thumb_img.to_rgba8();
    let (tw, th) = rgba_thumb.dimensions();
    let encoded_thumb = encode_rgba_to_avif(rgba_thumb.as_raw(), tw, th, THUMB_AVIF_QUALITY)?;
    write_file_atomic(&thumb_dest_path, &encoded_thumb)?;

    emit_progress(app, job_id, category, "Finalizado", 100);
    Ok(ProcessedImageDto {
        sha256_hash,
        relative_path,
        thumb_path,
        width,
        height,
        size_bytes,
    })
}

/// Processes a local image file directly into an explicit `data_dir` (used by importer and tests).
pub async fn process_image_file_into_dir(
    app: Option<AppHandle>,
    data_dir: PathBuf,
    source_path: PathBuf,
    explicit_thumb: Option<PathBuf>,
    category: AttachmentCategory,
    job_id: Option<String>,
) -> Result<ProcessedImageDto, String> {
    let job_id = job_id.unwrap_or_else(default_job_id);
    emit_progress(app.as_ref(), &job_id, category, "Leyendo archivo origen...", 5);

    tauri::async_runtime::spawn_blocking(move || {
        let bytes = fs::read(&source_path).map_err(|e| {
            format!("Error leyendo archivo de imagen '{}': {}", source_path.display(), e)
        })?;
        process_bytes_into_dir_blocking(
            app.as_ref(),
            &data_dir,
            bytes,
            Some(&source_path),
            explicit_thumb.as_deref(),
            category,
            &job_id,
        )
    })
    .await
    .map_err(|e| format!("Error en hilo de procesamiento de imagen: {}", e))?
}

/// Processes an image from a local file path into `<app_data_dir>`.
pub async fn process_image_file(
    app: AppHandle,
    source_path: String,
    category: AttachmentCategory,
    job_id: Option<String>,
) -> Result<ProcessedImageDto, String> {
    let data_dir = app_data_root(&app)?;
    process_image_file_into_dir(
        Some(app),
        data_dir,
        PathBuf::from(source_path),
        None,
        category,
        job_id,
    )
    .await
}

/// Processes raw image bytes directly into an explicit `data_dir` (used by notes service and tests).
pub async fn process_image_bytes_into_dir(
    app: Option<AppHandle>,
    data_dir: PathBuf,
    bytes: Vec<u8>,
    category: AttachmentCategory,
    job_id: Option<String>,
) -> Result<ProcessedImageDto, String> {
    let job_id = job_id.unwrap_or_else(default_job_id);
    emit_progress(app.as_ref(), &job_id, category, "Recibiendo imagen en memoria...", 5);

    tauri::async_runtime::spawn_blocking(move || {
        process_bytes_into_dir_blocking(
            app.as_ref(),
            &data_dir,
            bytes,
            None,
            None,
            category,
            &job_id,
        )
    })
    .await
    .map_err(|e| format!("Error en hilo de procesamiento de imagen: {}", e))?
}

/// Processes raw image bytes in memory (clipboard paste / drag & drop) into `<app_data_dir>`.
pub async fn process_image_bytes(
    app: AppHandle,
    bytes: Vec<u8>,
    category: AttachmentCategory,
    job_id: Option<String>,
) -> Result<ProcessedImageDto, String> {
    let data_dir = app_data_root(&app)?;
    process_image_bytes_into_dir(Some(app), data_dir, bytes, category, job_id).await
}
