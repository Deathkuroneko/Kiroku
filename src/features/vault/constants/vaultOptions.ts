import type { StorageRoot } from "@/types/core";
import type {
  VaultExecutionType,
  VaultSortBy,
  VaultStatus,
  VaultStorageStatus,
} from "@/types/vault";

export interface OptionMeta<T extends string> {
  value: T;
  label: string;
  badgeClass: string;
}

export const VAULT_STATUS_OPTIONS: OptionMeta<VaultStatus>[] = [
  {
    value: "pending",
    label: "Pendiente",
    badgeClass:
      "border-slate-500/30 bg-slate-500/12 text-slate-700 dark:border-slate-400/30 dark:bg-slate-400/15 dark:text-slate-300",
  },
  {
    value: "seen",
    label: "Visto",
    badgeClass:
      "border-sky-500/30 bg-sky-500/12 text-sky-700 dark:border-sky-400/30 dark:bg-sky-400/15 dark:text-sky-300",
  },
  {
    value: "playing",
    label: "Jugando",
    badgeClass:
      "border-violet-500/30 bg-violet-500/12 text-violet-700 dark:border-violet-400/30 dark:bg-violet-400/15 dark:text-violet-300",
  },
  {
    value: "completed",
    label: "Completado",
    badgeClass:
      "border-emerald-500/30 bg-emerald-500/12 text-emerald-700 dark:border-emerald-400/30 dark:bg-emerald-400/15 dark:text-emerald-300",
  },
  {
    value: "paused",
    label: "En pausa",
    badgeClass:
      "border-amber-500/35 bg-amber-500/15 text-amber-800 dark:border-amber-400/30 dark:bg-amber-400/15 dark:text-amber-300",
  },
  {
    value: "dropped",
    label: "Abandonado",
    badgeClass:
      "border-rose-500/30 bg-rose-500/12 text-rose-700 dark:border-rose-400/30 dark:bg-rose-400/15 dark:text-rose-300",
  },
];

export const VAULT_EXECUTION_OPTIONS: OptionMeta<VaultExecutionType>[] = [
  {
    value: "portable",
    label: "Portable",
    badgeClass:
      "border-cyan-500/30 bg-cyan-500/12 text-cyan-700 dark:border-cyan-400/30 dark:bg-cyan-400/15 dark:text-cyan-300",
  },
  {
    value: "installable",
    label: "Instalable",
    badgeClass:
      "border-blue-500/30 bg-blue-500/12 text-blue-700 dark:border-blue-400/30 dark:bg-blue-400/15 dark:text-blue-300",
  },
  {
    value: "emulated",
    label: "Emulado",
    badgeClass:
      "border-purple-500/30 bg-purple-500/12 text-purple-700 dark:border-purple-400/30 dark:bg-purple-400/15 dark:text-purple-300",
  },
  {
    value: "apk",
    label: "APK",
    badgeClass:
      "border-emerald-500/30 bg-emerald-500/12 text-emerald-700 dark:border-emerald-400/30 dark:bg-emerald-400/15 dark:text-emerald-300",
  },
  {
    value: "web",
    label: "Web",
    badgeClass:
      "border-orange-500/30 bg-orange-500/12 text-orange-700 dark:border-orange-400/30 dark:bg-orange-400/15 dark:text-orange-300",
  },
  {
    value: "other",
    label: "Otro",
    badgeClass:
      "border-slate-500/30 bg-slate-500/12 text-slate-700 dark:border-slate-400/30 dark:bg-slate-400/15 dark:text-slate-300",
  },
];

export const VAULT_STORAGE_OPTIONS: OptionMeta<VaultStorageStatus>[] = [
  {
    value: "pc",
    label: "En PC",
    badgeClass:
      "border-sky-500/30 bg-sky-500/12 text-sky-700 dark:border-sky-400/30 dark:bg-sky-400/15 dark:text-sky-300",
  },
  {
    value: "server",
    label: "En Servidor",
    badgeClass:
      "border-purple-500/30 bg-purple-500/12 text-purple-700 dark:border-purple-400/30 dark:bg-purple-400/15 dark:text-purple-300",
  },
  {
    value: "both",
    label: "PC y Servidor",
    badgeClass:
      "border-emerald-500/30 bg-emerald-500/12 text-emerald-700 dark:border-emerald-400/30 dark:bg-emerald-400/15 dark:text-emerald-300",
  },
  {
    value: "deleted",
    label: "Eliminado",
    badgeClass:
      "border-rose-500/30 bg-rose-500/12 text-rose-700 dark:border-rose-400/30 dark:bg-rose-400/15 dark:text-rose-300",
  },
  {
    value: "none",
    label: "Sin archivo",
    badgeClass:
      "border-slate-500/30 bg-slate-500/12 text-slate-600 dark:border-slate-500/30 dark:bg-slate-500/15 dark:text-slate-400",
  },
];

export const VAULT_SORT_OPTIONS: { value: VaultSortBy; label: string }[] = [
  { value: "updated_desc", label: "Recientes" },
  { value: "updated_asc", label: "Antiguos" },
  { value: "title_asc", label: "Título A–Z" },
  { value: "title_desc", label: "Título Z–A" },
  { value: "rating_desc", label: "Mejor puntuación" },
  { value: "size_desc", label: "Mayor tamaño" },
];

const statusMap = new Map(VAULT_STATUS_OPTIONS.map((o) => [o.value, o]));
const execMap = new Map(VAULT_EXECUTION_OPTIONS.map((o) => [o.value, o]));
const storageMap = new Map(VAULT_STORAGE_OPTIONS.map((o) => [o.value, o]));

export function getStatusMeta(v: VaultStatus) {
  return statusMap.get(v) ?? VAULT_STATUS_OPTIONS[0];
}

export function getExecutionMeta(v: VaultExecutionType) {
  return execMap.get(v) ?? VAULT_EXECUTION_OPTIONS[0];
}

export function getStorageMeta(v: VaultStorageStatus) {
  return storageMap.get(v) ?? VAULT_STORAGE_OPTIONS[4];
}

export function formatFileSize(bytes?: number | null): string {
  if (bytes === null || bytes === undefined || bytes < 0) return "—";
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  if (bytes < 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
  return `${(bytes / (1024 * 1024 * 1024)).toFixed(2)} GB`;
}

export function isWindowsPlatform(): boolean {
  if (typeof navigator === "undefined") return true;
  return navigator.userAgent.toLowerCase().includes("windows");
}

export function resolveVaultFullPath(
  root: StorageRoot | undefined,
  relativeFolder?: string | null,
  fileName?: string | null,
): string | null {
  const isWin = isWindowsPlatform();
  const base = isWin
    ? (root?.path_windows || root?.path_linux || "").trim()
    : (root?.path_linux || root?.path_windows || "").trim();
  const rel = (relativeFolder ?? "").trim();
  const file = (fileName ?? "").trim();

  if (!base && !rel && !file) return null;

  // If no storage root is assigned and `relativeFolder` holds an absolute path
  // (e.g., detected directly from a local file), preserve its root/UNC prefix cleanly.
  if (!base && rel) {
    const isWinAbs = /^[A-Za-z]:[\\/]/.test(rel) || rel.startsWith("\\\\");
    const isPosixAbs = rel.startsWith("/");
    if (isWinAbs || isPosixAbs) {
      const sep = isWinAbs ? "\\" : "/";
      const cleanRel = isWinAbs
        ? rel.replace(/\//g, "\\").replace(/\\+$/, "")
        : rel.replace(/\/+$/, "");
      return file ? `${cleanRel}${sep}${file}` : cleanRel;
    }
  }

  const sep = base.includes("\\") || (isWin && !base.includes("/")) ? "\\" : "/";
  const parts: string[] = [];
  if (base) {
    parts.push(base.replace(/[\\/]+$/, ""));
  }
  if (rel) {
    parts.push(
      ...rel
        .split(/[\\/]+/)
        .filter((s) => s.length > 0 && s !== "."),
    );
  }
  if (file) {
    parts.push(file);
  }
  return parts.length > 0 ? parts.join(sep) : null;
}
