import type { Component } from "vue";
import { Clapperboard, Gamepad2, Package } from "@lucide/vue";
import type {
  MediaItemDto,
  MediaSortBy,
  MediaStatus,
  MediaSubtype,
} from "@/types/media";

export interface MediaStatusMeta {
  value: MediaStatus;
  label: string;
  badgeClass: string;
  accentBarClass: string;
}

export interface MediaSubtypeMeta {
  value: MediaSubtype;
  label: string;
  icon: Component;
  badgeClass: string;
}

export const MEDIA_SUBTYPE_OPTIONS: MediaSubtypeMeta[] = [
  {
    value: "episodic",
    label: "Episódico",
    icon: Clapperboard,
    badgeClass:
      "border-sky-500/30 bg-sky-500/12 text-sky-700 dark:border-sky-400/30 dark:bg-sky-400/15 dark:text-sky-300",
  },
  {
    value: "game",
    label: "Juego",
    icon: Gamepad2,
    badgeClass:
      "border-purple-500/30 bg-purple-500/12 text-purple-700 dark:border-purple-400/30 dark:bg-purple-400/15 dark:text-purple-300",
  },
  {
    value: "general",
    label: "General",
    icon: Package,
    badgeClass:
      "border-slate-500/30 bg-slate-500/12 text-slate-700 dark:border-slate-400/30 dark:bg-slate-400/15 dark:text-slate-300",
  },
];

export const MEDIA_STATUS_OPTIONS: MediaStatusMeta[] = [
  {
    value: "none",
    label: "Sin estado",
    badgeClass:
      "border-slate-500/30 bg-slate-500/12 text-slate-600 dark:border-slate-500/30 dark:bg-slate-500/15 dark:text-slate-300",
    accentBarClass: "bg-slate-400",
  },
  {
    value: "pending",
    label: "Pendiente",
    badgeClass:
      "border-indigo-500/30 bg-indigo-500/12 text-indigo-700 dark:border-indigo-400/30 dark:bg-indigo-400/15 dark:text-indigo-300",
    accentBarClass: "bg-indigo-400",
  },
  {
    value: "watching",
    label: "Viendo",
    badgeClass:
      "border-sky-500/30 bg-sky-500/15 text-sky-700 dark:border-sky-400/35 dark:bg-sky-400/18 dark:text-sky-300",
    accentBarClass: "bg-sky-400",
  },
  {
    value: "playing",
    label: "Jugando",
    badgeClass:
      "border-teal-500/35 bg-teal-500/15 text-teal-700 dark:border-teal-400/35 dark:bg-teal-400/18 dark:text-teal-300",
    accentBarClass: "bg-teal-400",
  },
  {
    value: "completed",
    label: "Completado",
    badgeClass:
      "border-emerald-500/35 bg-emerald-500/15 text-emerald-700 dark:border-emerald-400/35 dark:bg-emerald-400/18 dark:text-emerald-300",
    accentBarClass: "bg-emerald-400",
  },
  {
    value: "paused",
    label: "En pausa",
    badgeClass:
      "border-amber-500/35 bg-amber-500/15 text-amber-800 dark:border-amber-400/35 dark:bg-amber-400/18 dark:text-amber-300",
    accentBarClass: "bg-amber-400",
  },
  {
    value: "dropped",
    label: "Abandonado",
    badgeClass:
      "border-rose-500/35 bg-rose-500/15 text-rose-700 dark:border-rose-400/35 dark:bg-rose-400/18 dark:text-rose-300",
    accentBarClass: "bg-rose-400",
  },
];

export const MEDIA_SORT_OPTIONS: { value: MediaSortBy; label: string }[] = [
  { value: "updated_desc", label: "Recientes" },
  { value: "position_asc", label: "Orden manual" },
  { value: "title_asc", label: "Título A–Z" },
  { value: "title_desc", label: "Título Z–A" },
  { value: "year_desc", label: "Año más reciente" },
];

const statusMap = new Map(MEDIA_STATUS_OPTIONS.map((o) => [o.value, o]));
const subtypeMap = new Map(MEDIA_SUBTYPE_OPTIONS.map((o) => [o.value, o]));

export function getMediaStatusMeta(status: MediaStatus): MediaStatusMeta {
  return statusMap.get(status) ?? MEDIA_STATUS_OPTIONS[0];
}

export function getMediaSubtypeMeta(subtype: MediaSubtype): MediaSubtypeMeta {
  return subtypeMap.get(subtype) ?? MEDIA_SUBTYPE_OPTIONS[2];
}

function strVal(val: unknown): string | null {
  if (val === null || val === undefined) return null;
  const s = String(val).trim();
  return s.length > 0 ? s : null;
}

export function formatMediaMetadataSummary(item: MediaItemDto): string {
  const m = item.metadata ?? {};
  const parts: string[] = [];

  if (item.subtype === "episodic") {
    const seasons = strVal(m.seasons);
    const episodes = strVal(m.episodes);
    const studio = strVal(m.studio) ?? strVal(m.author);
    if (seasons) parts.push(`${seasons} Temp.`);
    if (episodes) parts.push(`${episodes} Cap.`);
    if (parts.length === 0 && studio) parts.push(studio);
  } else if (item.subtype === "game") {
    const platform = strVal(m.platform);
    const hours = strVal(m.hours_played) ?? strVal(m.hoursPlayed);
    const dev = strVal(m.developer);
    if (platform) parts.push(platform);
    if (hours) parts.push(`${hours}h`);
    if (parts.length === 0 && dev) parts.push(dev);
  } else {
    const author = strVal(m.author) ?? strVal(m.studio);
    if (author) parts.push(author);
  }

  if (item.release_year) {
    parts.push(String(item.release_year));
  }
  return parts.join(" · ");
}

export function getMediaDetailRows(item: MediaItemDto): { label: string; value: string }[] {
  const m = item.metadata ?? {};
  const rows: { label: string; value: string }[] = [];

  if (item.release_year) {
    rows.push({ label: "Año", value: String(item.release_year) });
  }

  if (item.subtype === "episodic") {
    const studio = strVal(m.studio) ?? strVal(m.author);
    const seasons = strVal(m.seasons);
    const episodes = strVal(m.episodes);
    if (studio) rows.push({ label: "Estudio / Autor", value: studio });
    if (seasons) rows.push({ label: "Temporadas", value: seasons });
    if (episodes) rows.push({ label: "Capítulos", value: episodes });
  } else if (item.subtype === "game") {
    const dev = strVal(m.developer);
    const platform = strVal(m.platform);
    const hours = strVal(m.hours_played) ?? strVal(m.hoursPlayed);
    const progress = strVal(m.progress);
    if (dev) rows.push({ label: "Desarrollador", value: dev });
    if (platform) rows.push({ label: "Plataforma", value: platform });
    if (hours) rows.push({ label: "Horas jugadas", value: `${hours} h` });
    if (progress) rows.push({ label: "Progreso", value: progress });
  } else {
    const author = strVal(m.author) ?? strVal(m.studio);
    if (author) rows.push({ label: "Autor / Estudio", value: author });
  }

  return rows;
}
