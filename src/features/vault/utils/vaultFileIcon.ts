import type { Component } from "vue";
import {
  Disc,
  FileArchive,
  FileText,
  Film,
  Gamepad2,
  Image as ImageIcon,
  Music,
  Shield,
} from "@lucide/vue";

import type { VaultExecutionType } from "@/types/vault";

export interface VaultFileIconMeta {
  icon: Component;
  label: string;
  extLabel: string | null;
  badgeClass: string;
  iconClass: string;
  bgClass: string;
}

const VIDEO_EXTS = new Set(["mp4", "mkv", "avi", "mov", "webm", "wmv", "flv"]);
const PDF_EXTS = new Set(["pdf"]);
const DOC_EXTS = new Set(["epub", "cbz", "cbr", "docx", "doc", "txt", "md"]);
const ARCHIVE_EXTS = new Set(["zip", "7z", "rar", "tar", "gz", "xz"]);
const DISC_EXTS = new Set(["iso", "bin", "cue"]);
const EXEC_EXTS = new Set(["exe", "msi", "apk", "appimage", "sh", "bat"]);
const IMAGE_EXTS = new Set(["png", "jpg", "jpeg", "webp", "avif", "gif"]);
const AUDIO_EXTS = new Set(["mp3", "flac", "wav", "ogg", "m4a"]);

function extractNormalizedExt(
  fileExt?: string | null,
  fileName?: string | null,
): string | null {
  const cleanExt = fileExt?.trim().replace(/^\.+/, "").toLowerCase();
  if (cleanExt) return cleanExt;

  const trimmedName = fileName?.trim();
  if (trimmedName) {
    const dotIdx = trimmedName.lastIndexOf(".");
    if (dotIdx > 0 && dotIdx < trimmedName.length - 1) {
      const fromName = trimmedName.slice(dotIdx + 1).trim().toLowerCase();
      if (fromName && fromName.length <= 10 && /^[a-z0-9]+$/.test(fromName)) {
        return fromName;
      }
    }
  }
  return null;
}

/**
 * Resolves a semantic file-type icon and Tailwind accent classes for Vault items
 * without a cover image, based on `file_ext`, `file_name`, and `execution_type`.
 */
export function resolveVaultFileIcon(
  fileExt?: string | null,
  fileName?: string | null,
  executionType?: VaultExecutionType | null,
): VaultFileIconMeta {
  const ext = extractNormalizedExt(fileExt, fileName);
  const extLabel = ext ? `.${ext.toUpperCase()}` : null;

  if (ext && VIDEO_EXTS.has(ext)) {
    return {
      icon: Film,
      label: "Video",
      extLabel,
      badgeClass:
        "border-purple-500/35 bg-purple-500/15 text-purple-700 dark:border-purple-400/35 dark:bg-purple-400/15 dark:text-purple-300",
      iconClass: "text-purple-500 dark:text-purple-400",
      bgClass: "bg-purple-500/8 dark:bg-purple-500/10",
    };
  }

  if (ext && PDF_EXTS.has(ext)) {
    return {
      icon: FileText,
      label: "PDF",
      extLabel,
      badgeClass:
        "border-rose-500/35 bg-rose-500/15 text-rose-700 dark:border-rose-400/35 dark:bg-rose-400/15 dark:text-rose-300",
      iconClass: "text-rose-500 dark:text-rose-400",
      bgClass: "bg-rose-500/8 dark:bg-rose-500/10",
    };
  }

  if (ext && DOC_EXTS.has(ext)) {
    return {
      icon: FileText,
      label: "Documento",
      extLabel,
      badgeClass:
        "border-blue-500/35 bg-blue-500/15 text-blue-700 dark:border-blue-400/35 dark:bg-blue-400/15 dark:text-blue-300",
      iconClass: "text-blue-500 dark:text-blue-400",
      bgClass: "bg-blue-500/8 dark:bg-blue-500/10",
    };
  }

  if (ext && ARCHIVE_EXTS.has(ext)) {
    return {
      icon: FileArchive,
      label: "Comprimido",
      extLabel,
      badgeClass:
        "border-amber-500/35 bg-amber-500/15 text-amber-800 dark:border-amber-400/35 dark:bg-amber-400/15 dark:text-amber-300",
      iconClass: "text-amber-600 dark:text-amber-400",
      bgClass: "bg-amber-500/8 dark:bg-amber-500/10",
    };
  }

  if (ext && DISC_EXTS.has(ext)) {
    return {
      icon: Disc,
      label: "Imagen de disco",
      extLabel,
      badgeClass:
        "border-emerald-500/35 bg-emerald-500/15 text-emerald-700 dark:border-emerald-400/35 dark:bg-emerald-400/15 dark:text-emerald-300",
      iconClass: "text-emerald-600 dark:text-emerald-400",
      bgClass: "bg-emerald-500/8 dark:bg-emerald-500/10",
    };
  }

  if (ext && EXEC_EXTS.has(ext)) {
    return {
      icon: Gamepad2,
      label: "Ejecutable / Juego",
      extLabel,
      badgeClass:
        "border-emerald-500/35 bg-emerald-500/15 text-emerald-700 dark:border-emerald-400/35 dark:bg-emerald-400/15 dark:text-emerald-300",
      iconClass: "text-emerald-600 dark:text-emerald-400",
      bgClass: "bg-emerald-500/8 dark:bg-emerald-500/10",
    };
  }

  if (ext && IMAGE_EXTS.has(ext)) {
    return {
      icon: ImageIcon,
      label: "Imagen",
      extLabel,
      badgeClass:
        "border-cyan-500/35 bg-cyan-500/15 text-cyan-700 dark:border-cyan-400/35 dark:bg-cyan-400/15 dark:text-cyan-300",
      iconClass: "text-cyan-600 dark:text-cyan-400",
      bgClass: "bg-cyan-500/8 dark:bg-cyan-500/10",
    };
  }

  if (ext && AUDIO_EXTS.has(ext)) {
    return {
      icon: Music,
      label: "Audio",
      extLabel,
      badgeClass:
        "border-pink-500/35 bg-pink-500/15 text-pink-700 dark:border-pink-400/35 dark:bg-pink-400/15 dark:text-pink-300",
      iconClass: "text-pink-500 dark:text-pink-400",
      bgClass: "bg-pink-500/8 dark:bg-pink-500/10",
    };
  }

  if (
    !ext &&
    (executionType === "installable" ||
      executionType === "portable" ||
      executionType === "emulated" ||
      executionType === "apk")
  ) {
    return {
      icon: Gamepad2,
      label: "Aplicación / Juego",
      extLabel: null,
      badgeClass:
        "border-emerald-500/35 bg-emerald-500/15 text-emerald-700 dark:border-emerald-400/35 dark:bg-emerald-400/15 dark:text-emerald-300",
      iconClass: "text-emerald-600 dark:text-emerald-400",
      bgClass: "bg-emerald-500/8 dark:bg-emerald-500/10",
    };
  }

  return {
    icon: Shield,
    label: "Archivo Vault",
    extLabel,
    badgeClass:
      "border-surface-300/80 bg-surface-200/70 text-surface-600 dark:border-surface-700 dark:bg-surface-800 dark:text-surface-300",
    iconClass: "text-surface-400 dark:text-surface-500",
    bgClass: "bg-surface-100/70 dark:bg-surface-900/60",
  };
}
