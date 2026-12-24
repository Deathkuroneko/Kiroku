import { computed, reactive, ref, watch } from "vue";
import { useToast } from "primevue/usetoast";

import type { Attachment } from "@/types/core";
import type {
  MediaItemDto,
  MediaItemInput,
  MediaMetadata,
  MediaStatus,
  MediaSubtype,
} from "@/types/media";
import { useMediaStore } from "@/stores/useMediaStore";
import { useDrawerCoverLifecycle } from "@/shared/composables/useDrawerCoverLifecycle";
import type { PairItem } from "@/shared/components/DynamicPairsEditor.vue";

export interface MediaTargetOption {
  value: string;
  label: string;
  searchLabel: string;
  kind: "title" | "collection";
}

function opt(val: string): string | null {
  const t = val.trim();
  return t.length > 0 ? t : null;
}

function asStr(val: unknown): string {
  if (val === null || val === undefined) return "";
  return String(val);
}

function asNumOrNull(val: unknown): number | null {
  if (val === null || val === undefined || val === "") return null;
  const n = Number(val);
  return Number.isFinite(n) ? n : null;
}

function parseMediaTarget(raw: string): {
  title_id: string | null;
  collection_id: string | null;
} {
  if (raw.startsWith("col:")) {
    return { title_id: null, collection_id: raw.slice(4) };
  }
  if (raw.startsWith("title:")) {
    return { title_id: raw.slice(6), collection_id: null };
  }
  return { title_id: null, collection_id: null };
}

export function useMediaForm(
  isOpen: () => boolean,
  getEditingItem: () => MediaItemDto | null,
  onSaved: () => void,
) {
  const media = useMediaStore();
  const toast = useToast();

  const saving = ref(false);
  const coverAttachment = ref<Attachment | null>(null);
  const linkPairs = ref<PairItem[]>([]);
  const customPairs = ref<PairItem[]>([]);

  const { activeUploadJobId, resetForSession, completeOnSave } =
    useDrawerCoverLifecycle("media", isOpen, coverAttachment);

  const form = reactive({
    target_key: "",
    subtype: "episodic" as MediaSubtype,
    title: "",
    alt_title_en: "",
    alt_title_jp: "",
    alt_title_romaji: "",
    status: "none" as MediaStatus,
    release_year: null as number | null,
    synopsis: "",
    notes: "",
    tag_ids: [] as string[],
    // Adaptive metadata fields
    studio: "",
    author: "",
    seasons: null as number | null,
    episodes: null as number | null,
    developer: "",
    platform: "",
    hours_played: null as number | null,
    progress: "",
  });

  const targetOptions = computed<MediaTargetOption[]>(() => {
    const list: MediaTargetOption[] = [];
    for (const t of media.tree) {
      list.push({
        value: `title:${t.id}`,
        label: t.name,
        searchLabel: t.name,
        kind: "title",
      });
      for (const c of t.collections) {
        list.push({
          value: `col:${c.id}`,
          label: c.name,
          searchLabel: `${t.name} › ${c.name}`,
          kind: "collection",
        });
      }
    }
    return list;
  });

  function defaultTargetKey(): string {
    if (media.selectedCollectionId) return `col:${media.selectedCollectionId}`;
    if (media.selectedTitleId) return `title:${media.selectedTitleId}`;
    if (media.tree[0]) return `title:${media.tree[0].id}`;
    return "";
  }

  function hydrate(item: MediaItemDto | null) {
    resetForSession(item?.attachment_id ?? null);
    const m = item?.metadata ?? {};
    form.target_key = item
      ? item.collection_is_default
        ? `title:${item.title_id}`
        : `col:${item.collection_id}`
      : defaultTargetKey();
    form.subtype = item?.subtype ?? "episodic";
    form.title = item?.title ?? "";
    form.alt_title_en = item?.alt_title_en ?? "";
    form.alt_title_jp = item?.alt_title_jp ?? "";
    form.alt_title_romaji = item?.alt_title_romaji ?? "";
    form.status = item?.status ?? "none";
    form.release_year = item?.release_year ?? null;
    form.synopsis = item?.synopsis ?? "";
    form.notes = item?.notes ?? "";
    form.tag_ids = item ? [...item.tag_ids] : [];

    form.studio = asStr(m.studio);
    form.author = asStr(m.author);
    form.seasons = asNumOrNull(m.seasons);
    form.episodes = asNumOrNull(m.episodes);
    form.developer = asStr(m.developer);
    form.platform = asStr(m.platform);
    form.hours_played = asNumOrNull(m.hours_played ?? m.hoursPlayed);
    form.progress = asStr(m.progress);

    coverAttachment.value =
      item?.attachment_id && item.cover_path && item.cover_thumb_path
        ? {
            id: item.attachment_id,
            sha256_hash: "",
            category: "media",
            relative_path: item.cover_path,
            thumb_path: item.cover_thumb_path,
            width: null,
            height: null,
            size_bytes: null,
            created_at: item.created_at,
          }
        : null;

    linkPairs.value = (item?.links ?? []).map((l) => ({ first: l.label, second: l.url }));
    customPairs.value = (item?.custom_fields ?? []).map((f) => ({
      first: f.key,
      second: f.value,
    }));
  }

  watch(
    () => [isOpen(), getEditingItem()] as const,
    ([open, item]) => {
      if (open) hydrate(item);
    },
    { immediate: true },
  );

  function buildMetadata(): MediaMetadata {
    const meta: MediaMetadata = {};
    if (form.subtype === "episodic") {
      if (form.studio.trim()) meta.studio = form.studio.trim();
      if (form.seasons !== null) meta.seasons = form.seasons;
      if (form.episodes !== null) meta.episodes = form.episodes;
    } else if (form.subtype === "game") {
      if (form.developer.trim()) meta.developer = form.developer.trim();
      if (form.platform.trim()) meta.platform = form.platform.trim();
      if (form.hours_played !== null) meta.hours_played = form.hours_played;
      if (form.progress.trim()) meta.progress = form.progress.trim();
    } else {
      if (form.author.trim()) meta.author = form.author.trim();
    }
    return meta;
  }

  async function submit() {
    const target = parseMediaTarget(form.target_key);
    if (!target.title_id && !target.collection_id) {
      toast.add({
        severity: "warn",
        summary: "Ubicación requerida",
        detail: "Crea o selecciona primero una Biblioteca en el panel izquierdo.",
        life: 3500,
      });
      return;
    }
    if (!form.title.trim()) {
      toast.add({
        severity: "warn",
        summary: "Título obligatorio",
        detail: "Escribe el título de la ficha antes de guardar.",
        life: 3000,
      });
      return;
    }

    saving.value = true;
    try {
      const payload: MediaItemInput = {
        ...target,
        subtype: form.subtype,
        title: form.title.trim(),
        alt_title_en: opt(form.alt_title_en),
        alt_title_jp: opt(form.alt_title_jp),
        alt_title_romaji: opt(form.alt_title_romaji),
        status: form.status,
        release_year: form.release_year,
        synopsis: opt(form.synopsis),
        notes: opt(form.notes),
        attachment_id: coverAttachment.value?.id ?? null,
        metadata: buildMetadata(),
        links: linkPairs.value
          .filter((p) => p.second.trim().length > 0)
          .map((p) => ({ label: p.first.trim() || p.second.trim(), url: p.second.trim() })),
        custom_fields: customPairs.value
          .filter((p) => p.first.trim().length > 0)
          .map((p) => ({ key: p.first.trim(), value: p.second.trim() })),
        tag_ids: form.tag_ids,
      };

      const editing = getEditingItem();
      const saved = await media.saveItem(payload, editing?.id);
      const pendingCover = completeOnSave(saved.id, saved.attachment_id, payload.title);

      toast.add({
        severity: "success",
        summary: editing ? "Ficha actualizada" : "Ficha creada",
        detail: pendingCover
          ? `${payload.title} · Portada procesándose en segundo plano`
          : payload.title,
        life: 2800,
      });
      onSaved();
    } catch (err) {
      toast.add({
        severity: "error",
        summary: "Error guardando ficha Media",
        detail: err instanceof Error ? err.message : String(err),
        life: 4000,
      });
    } finally {
      saving.value = false;
    }
  }

  return {
    saving,
    coverAttachment,
    activeUploadJobId,
    linkPairs,
    customPairs,
    form,
    targetOptions,
    submit,
  };
}
