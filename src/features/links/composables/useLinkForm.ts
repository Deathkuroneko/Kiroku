import { computed, reactive, ref, watch } from "vue";
import { useDebounceFn } from "@vueuse/core";
import { useToast } from "primevue/usetoast";

import type { LinkDuplicateMatchDto, LinkItemDto } from "@/types/links";
import { isTauriRuntime, linksCheckDuplicateUrl } from "@/api";
import { useLinksStore } from "@/stores/useLinksStore";
import { useFormDraft } from "@/shared/composables/useFormDraft";

export const CUSTOM_LINK_KIND_VALUE = "__custom__";

interface LinkFormDraft {
  url: string;
  title: string;
  folderId: string | null;
  selectedKind: string;
  customKind: string;
  notes: string;
  tagIds: string[];
  isFavorite: boolean;
}

export function useLinkForm(
  isOpen: () => boolean,
  getEditingItem: () => LinkItemDto | null,
  onSaved: () => void,
) {
  const links = useLinksStore();
  const toast = useToast();

  const form = reactive<LinkFormDraft>({
    url: "",
    title: "",
    folderId: null,
    selectedKind: "Herramienta",
    customKind: "",
    notes: "",
    tagIds: [],
    isFavorite: false,
  });

  const duplicates = ref<LinkDuplicateMatchDto[]>([]);
  const saving = ref(false);
  let dupSeq = 0;

  const folderOptions = computed(() => [
    { id: null as string | null, name: "Sin carpeta" },
    ...links.folders.map((f) => ({ id: f.id as string | null, name: f.name })),
  ]);

  const kindOptions = computed(() => [
    ...links.kinds.map((k) => ({ label: k, value: k })),
    { label: "Otro (nuevo tipo)...", value: CUSTOM_LINK_KIND_VALUE },
  ]);

  function getEmptyState(): LinkFormDraft {
    return {
      url: "",
      title: "",
      folderId: links.uncategorizedOnly ? null : links.selectedFolderId,
      selectedKind: links.selectedKind ?? "Herramienta",
      customKind: "",
      notes: "",
      tagIds: links.selectedTagId ? [links.selectedTagId] : [],
      isFavorite: false,
    };
  }

  function getState(): LinkFormDraft {
    return {
      url: form.url,
      title: form.title,
      folderId: form.folderId,
      selectedKind: form.selectedKind,
      customKind: form.customKind,
      notes: form.notes,
      tagIds: [...form.tagIds],
      isFavorite: form.isFavorite,
    };
  }

  function applyState(state: LinkFormDraft) {
    form.url = state.url ?? "";
    form.title = state.title ?? "";
    const validFolder =
      state.folderId === null ||
      links.folders.some((f) => f.id === state.folderId);
    form.folderId = validFolder ? state.folderId : null;
    form.selectedKind = state.selectedKind ?? "Herramienta";
    form.customKind = state.customKind ?? "";
    form.notes = state.notes ?? "";
    form.tagIds = Array.isArray(state.tagIds) ? [...state.tagIds] : [];
    form.isFavorite = Boolean(state.isFavorite);
  }

  const draft = useFormDraft<LinkFormDraft>({
    storageKey: "kiroku:draft:links",
    isOpen,
    isEditing: () => getEditingItem() !== null,
    getState,
    applyState,
    getEmptyState,
    onClearDraft: () => {
      duplicates.value = [];
      dupSeq++;
    },
  });

  const checkDuplicatesDebounced = useDebounceFn(async (rawUrl: string) => {
    const trimmed = rawUrl.trim();
    if (!trimmed || !isTauriRuntime()) {
      duplicates.value = [];
      return;
    }
    const seq = ++dupSeq;
    try {
      const matches = await linksCheckDuplicateUrl(trimmed, getEditingItem()?.id ?? null);
      if (seq === dupSeq) {
        duplicates.value = matches;
      }
    } catch {
      if (seq === dupSeq) {
        duplicates.value = [];
      }
    }
  }, 300);

  watch(
    () => form.url,
    (val) => {
      if (!isOpen()) return;
      void checkDuplicatesDebounced(val);
    },
  );

  watch(
    () => [isOpen(), getEditingItem()] as const,
    ([open, item]) => {
      if (!open) return;
      duplicates.value = [];
      dupSeq++;

      if (!item) {
        draft.initCreationSession();
        if (form.url.trim()) {
          void checkDuplicatesDebounced(form.url);
        }
        return;
      }

      form.url = item.url;
      form.title = item.title;
      form.folderId = item.folder_id;
      if (links.kinds.includes(item.kind)) {
        form.selectedKind = item.kind;
        form.customKind = "";
      } else {
        form.selectedKind = CUSTOM_LINK_KIND_VALUE;
        form.customKind = item.kind;
      }
      form.notes = item.notes;
      form.tagIds = item.tags.map((t) => t.id);
      form.isFavorite = item.is_favorite;

      draft.initEditSession();
    },
  );

  async function submit() {
    const trimmedUrl = form.url.trim();
    const trimmedTitle = form.title.trim();
    if (!trimmedUrl) {
      toast.add({
        severity: "warn",
        summary: "URL requerida",
        detail: "Ingresa la dirección del recurso.",
        life: 2500,
      });
      return;
    }
    if (!trimmedTitle) {
      toast.add({
        severity: "warn",
        summary: "Título requerido",
        detail: "Escribe un título descriptivo para el recurso.",
        life: 2500,
      });
      return;
    }

    const finalKind =
      form.selectedKind === CUSTOM_LINK_KIND_VALUE
        ? form.customKind.trim() || "Herramienta"
        : form.selectedKind;

    saving.value = true;
    try {
      const editing = getEditingItem();
      await links.saveLink({
        id: editing?.id ?? null,
        folder_id: form.folderId,
        title: trimmedTitle,
        url: trimmedUrl,
        notes: form.notes.trim(),
        kind: finalKind,
        is_favorite: form.isFavorite,
        tag_ids: form.tagIds,
      });
      draft.clearOnSave();
      toast.add({
        severity: "success",
        summary: editing ? "Recurso actualizado" : "Recurso guardado",
        detail: trimmedTitle,
        life: 2500,
      });
      onSaved();
    } catch (err) {
      toast.add({
        severity: "error",
        summary: "No se pudo guardar",
        detail: err instanceof Error ? err.message : String(err),
        life: 4000,
      });
    } finally {
      saving.value = false;
    }
  }

  return {
    form,
    duplicates,
    saving,
    folderOptions,
    kindOptions,
    isDirty: draft.isDirty,
    draftRestored: draft.draftRestored,
    hasActiveDraft: draft.hasActiveDraft,
    clearDraft: draft.clearDraft,
    requestClose: draft.requestClose,
    submit,
  };
}
