use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;

use sqlx::SqlitePool;
use tauri::AppHandle;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use crate::infrastructure::paths::{app_data_root, normalize_relative_path};
use crate::infrastructure::repositories::notes_repo;

const NOTE_IMG_SCHEME: &str = "kiroku-note-img://";

pub fn sanitize_note_slug(title: &str) -> String {
    let mut out = String::new();
    let mut prev_sep = false;

    for ch in title.trim().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_sep = false;
        } else if ch.is_alphabetic() {
            // Map common Spanish accented letters cleanly to ASCII
            let mapped = match ch.to_lowercase().next().unwrap_or(ch) {
                'á' | 'à' | 'ä' | 'â' => 'a',
                'é' | 'è' | 'ë' | 'ê' => 'e',
                'í' | 'ì' | 'ï' | 'î' => 'i',
                'ó' | 'ò' | 'ö' | 'ô' => 'o',
                'ú' | 'ù' | 'ü' | 'û' => 'u',
                'ñ' => 'n',
                _ => '-',
            };
            if mapped == '-' {
                if !prev_sep && !out.is_empty() {
                    out.push('-');
                    prev_sep = true;
                }
            } else {
                out.push(mapped);
                prev_sep = false;
            }
        } else if !prev_sep && !out.is_empty() {
            out.push('-');
            prev_sep = true;
        }
    }

    let trimmed = out.trim_matches('-');
    if trimmed.is_empty() {
        "nota".to_string()
    } else {
        trimmed.chars().take(64).collect()
    }
}

struct IndexedImage {
    number: usize,
    zip_rel_path: String,
    disk_rel_path: String,
}

#[derive(Clone, Copy)]
enum ImageReplaceMode {
    PlainText,
    StandaloneMarkdown,
    ZipPlainText,
    ZipMarkdown,
}

/// Scans `content` for Markdown image tokens `![...](kiroku-note-img://<path>)` (or `attachments/notes/...`),
/// assigns sequential numbers in order of appearance, and replaces them according to `mode`.
fn rewrite_note_images(
    content: &str,
    attachment_paths: &[String],
    mode: ImageReplaceMode,
) -> (String, Vec<IndexedImage>, Vec<usize>) {
    let mut out = String::with_capacity(content.len());
    let mut images: Vec<IndexedImage> = Vec::new();
    let mut path_to_num: HashMap<String, usize> = HashMap::new();

    let mut register = |raw_path: &str| -> (usize, String, bool) {
        let clean = raw_path.trim().trim_start_matches('/').to_string();
        if let Some(&num) = path_to_num.get(&clean) {
            return (num, format!("imagenes/imagen_{:02}.avif", num), false);
        }
        let num = images.len() + 1;
        let zip_rel = format!("imagenes/imagen_{:02}.avif", num);
        path_to_num.insert(clean.clone(), num);
        images.push(IndexedImage {
            number: num,
            zip_rel_path: zip_rel.clone(),
            disk_rel_path: clean,
        });
        (num, zip_rel, true)
    };

    let bytes = content.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'!' && i + 1 < bytes.len() && bytes[i + 1] == b'[' {
            if let Some(close_bracket_rel) = content[i + 2..].find("](") {
                let target_start = i + 2 + close_bracket_rel + 2;
                if let Some(close_paren_rel) = content[target_start..].find(')') {
                    let target = content[target_start..target_start + close_paren_rel].trim();
                    let matched_rel = if let Some(rest) = target.strip_prefix(NOTE_IMG_SCHEME) {
                        Some(rest)
                    } else if target.starts_with("attachments/") {
                        Some(target)
                    } else {
                        None
                    };

                    if let Some(rel) = matched_rel {
                        let (num, zip_rel, _) = register(rel);
                        match mode {
                            ImageReplaceMode::PlainText => {
                                out.push_str(&format!("[Imagen {}]", num));
                            }
                            ImageReplaceMode::StandaloneMarkdown => {
                                out.push_str(&format!("*[Imagen {}]*", num));
                            }
                            ImageReplaceMode::ZipPlainText => {
                                out.push_str(&format!("[Imagen {} -> {}]", num, zip_rel));
                            }
                            ImageReplaceMode::ZipMarkdown => {
                                out.push_str(&format!("![Imagen {}]({})", num, zip_rel));
                            }
                        }
                        i = target_start + close_paren_rel + 1;
                        continue;
                    }
                }
            }
        }

        let ch = content[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }

    // Track attachments that exist on the note but were not referenced inline
    let mut unembedded_numbers = Vec::new();
    for att_path in attachment_paths {
        let clean = att_path.trim().trim_start_matches('/').to_string();
        if !clean.is_empty() {
            let (num, _, is_new) = register(&clean);
            if is_new {
                unembedded_numbers.push(num);
            }
        }
    }

    (out, images, unembedded_numbers)
}

fn ensure_parent_dir(target_path: &Path) -> Result<(), String> {
    if let Some(parent) = target_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("No se pudo crear la carpeta destino: {}", e))?;
        }
    }
    Ok(())
}

/// Exports a single note as clean `.txt` or `.md` without internal `kiroku-note-img://` links.
pub async fn export_note_text(
    pool: &SqlitePool,
    note_id: &str,
    target_path: &Path,
    format: &str,
) -> Result<(), String> {
    let note = notes_repo::get_by_id(pool, note_id)
        .await?
        .ok_or_else(|| format!("Nota '{}' no encontrada.", note_id))?;

    let fmt = format.trim().to_ascii_lowercase();
    let mode = match fmt.as_str() {
        "txt" => ImageReplaceMode::PlainText,
        "md" => ImageReplaceMode::StandaloneMarkdown,
        other => {
            return Err(format!(
                "Formato de exportación inválido '{}'. Usa 'txt' o 'md'.",
                other
            ))
        }
    };

    let att_paths: Vec<String> = note.attachments.iter().map(|a| a.file_path.clone()).collect();
    let (body, _, unembedded) = rewrite_note_images(&note.content, &att_paths, mode);

    let mut output = if fmt == "md" {
        format!("# {}\n\n{}", note.title, body)
    } else {
        format!("{}\n\n{}", note.title, body)
    };

    if !unembedded.is_empty() {
        output.push_str("\n\n---\n");
        if fmt == "md" {
            output.push_str("## Imágenes adjuntas\n");
            for num in unembedded {
                output.push_str(&format!("- *[Imagen {}]*\n", num));
            }
        } else {
            output.push_str("Imágenes adjuntas:\n");
            for num in unembedded {
                output.push_str(&format!("- [Imagen {}]\n", num));
            }
        }
    }

    ensure_parent_dir(target_path)?;
    fs::write(target_path, output.as_bytes())
        .map_err(|e| format!("Error escribiendo archivo exportado: {}", e))?;
    Ok(())
}

/// Exports a single note as a self-contained `.zip` containing `<slug>.txt`, `<slug>.md`,
/// and `imagenes/imagen_0N.avif` copied directly from `data_dir` without re-encoding.
pub async fn export_note_zip_in_dir(
    pool: &SqlitePool,
    data_dir: &Path,
    note_id: &str,
    target_path: &Path,
) -> Result<u64, String> {
    let note = notes_repo::get_by_id(pool, note_id)
        .await?
        .ok_or_else(|| format!("Nota '{}' no encontrada.", note_id))?;

    let slug = sanitize_note_slug(&note.title);
    let att_paths: Vec<String> = note.attachments.iter().map(|a| a.file_path.clone()).collect();

    let (txt_body, images, unembedded_txt) =
        rewrite_note_images(&note.content, &att_paths, ImageReplaceMode::ZipPlainText);
    let (md_body, _, unembedded_md) =
        rewrite_note_images(&note.content, &att_paths, ImageReplaceMode::ZipMarkdown);

    let mut txt_doc = format!("{}\n\n{}", note.title, txt_body);
    if !unembedded_txt.is_empty() {
        txt_doc.push_str("\n\n---\nImágenes adjuntas:\n");
        for num in &unembedded_txt {
            txt_doc.push_str(&format!(
                "- [Imagen {} -> imagenes/imagen_{:02}.avif]\n",
                num, num
            ));
        }
    }

    let mut md_doc = format!("# {}\n\n{}", note.title, md_body);
    if !unembedded_md.is_empty() {
        md_doc.push_str("\n\n---\n## Imágenes adjuntas\n\n");
        for num in &unembedded_md {
            md_doc.push_str(&format!(
                "![Imagen {}](imagenes/imagen_{:02}.avif)\n\n",
                num, num
            ));
        }
    }

    ensure_parent_dir(target_path)?;
    let file = File::create(target_path)
        .map_err(|e| format!("No se pudo crear el archivo ZIP: {}", e))?;
    let mut zip = ZipWriter::new(file);

    let deflated = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);

    zip.start_file(format!("{}.txt", slug), deflated)
        .map_err(|e| e.to_string())?;
    zip.write_all(txt_doc.as_bytes()).map_err(|e| e.to_string())?;

    zip.start_file(format!("{}.md", slug), deflated)
        .map_err(|e| e.to_string())?;
    zip.write_all(md_doc.as_bytes()).map_err(|e| e.to_string())?;

    let mut packed_images = 0_u64;
    for img in &images {
        let Ok(norm) = normalize_relative_path(Path::new(&img.disk_rel_path)) else {
            continue;
        };
        let mut disk_path = data_dir.to_path_buf();
        for seg in norm.split('/') {
            if !seg.is_empty() {
                disk_path.push(seg);
            }
        }
        if !disk_path.is_file() {
            continue;
        }
        let mut buf = Vec::new();
        if File::open(&disk_path)
            .and_then(|mut f| f.read_to_end(&mut buf))
            .is_ok()
        {
            zip.start_file(&img.zip_rel_path, stored)
                .map_err(|e| e.to_string())?;
            zip.write_all(&buf).map_err(|e| e.to_string())?;
            packed_images += 1;
        }
    }

    zip.finish()
        .map_err(|e| format!("Error cerrando ZIP de nota: {}", e))?;
    let _ = images.iter().map(|i| i.number).count();

    Ok(packed_images)
}

pub async fn export_note_zip(
    pool: &SqlitePool,
    app: &AppHandle,
    note_id: &str,
    target_path: &Path,
) -> Result<u64, String> {
    let data_dir = app_data_root(app)?;
    export_note_zip_in_dir(pool, &data_dir, note_id, target_path).await
}
