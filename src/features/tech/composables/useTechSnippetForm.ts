import { computed, reactive, ref, watch } from "vue";
import { useToast } from "primevue/usetoast";

import type { Attachment } from "@/types/core";
import type {
  TechBlockType,
  TechSnippetDto,
  TechSnippetInput,
} from "@/types/tech";
import { useTechStore } from "@/stores/useTechStore";
import { useDrawerCoverLifecycle } from "@/shared/composables/useDrawerCoverLifecycle";
import { useFormDraft } from "@/shared/composables/useFormDraft";
import {
  buildComfyDescription,
  parseComfyDescription,
} from "@/features/tech/utils/comfyMeta";

export type TechEditorMode = "info" | "comfy";

export interface TechTargetOption {
  value: string;
  label: string;
  searchLabel: string;
  kind: "title" | "category" | "subtitle";
  color?: string;
  isPrimary?: boolean;
}

export interface EditableBlock {
  localKey: string;
  id: string | null;
  block_type: TechBlockType;
  title: string;
  language: string;
  content: string;
  is_collapsed: boolean;
}

interface TechSnippetDraft {
  target_key: string;
  title: string;
  description: string;
  is_favorite: boolean;
  editorMode: TechEditorMode;
  comfy: {
    steps: string;
    cfg: string;
    sampler: string;
    scheduler: string;
    seed: string;
    clipSkip: string;
    extraText: string;
  };
  coverAttachment: Attachment | null;
  blocks: Omit<EditableBlock, "localKey">[];
}

function makeKey(): string {
  return `blk_${Date.now()}_${Math.random().toString(36).slice(2, 7)}`;
}

function opt(val: string): string | null {
  const t = val.trim();
  return t.length > 0 ? t : null;
}

function parseTargetValue(raw: string): {
  title_id: string | null;
  category_id: string | null;
  subtitle_id: string | null;
} {
  if (raw.startsWith("sub:")) {
    return { title_id: null, category_id: null, subtitle_id: raw.slice(4) };
  }
  if (raw.startsWith("cat:")) {
    return { title_id: null, category_id: raw.slice(4), subtitle_id: null };
  }
  if (raw.startsWith("title:")) {
    return { title_id: raw.slice(6), category_id: null, subtitle_id: null };
  }
  return { title_id: null, category_id: null, subtitle_id: null };
}

export function useTechSnippetForm(
  isOpen: () => boolean,
  getEditingSnippet: () => TechSnippetDto | null,
  onSaved: () => void,
) {
  const tech = useTechStore();
  const toast = useToast();

  const saving = ref(false);
  const editorMode = ref<TechEditorMode>("info");
  const coverAttachment = ref<Attachment | null>(null);
  const blocks = ref<EditableBlock[]>([]);

  const {
    activeUploadJobId,
    resetForSession,
    trackRestoredDraftCover,
    discardDraftCover,
    completeOnSave,
  } = useDrawerCoverLifecycle(
    "tech",
    isOpen,
    coverAttachment,
    () => getEditingSnippet() === null,
  );

  const form = reactive({
    target_key: "",
    title: "",
    description: "",
    is_favorite: false,
  });

  const comfy = reactive({
    steps: "",
    cfg: "",
    sampler: "",
    scheduler: "",
    seed: "",
    clipSkip: "",
    extraText: "",
  });

  const targetOptions = computed<TechTargetOption[]>(() => {
    const list: TechTargetOption[] = [];
    for (const t of tech.tree) {
      list.push({
        value: `title:${t.id}`,
        label: t.name,
        searchLabel: t.name,
        kind: "title",
      });
      for (const c of t.categories) {
        list.push({
          value: `cat:${c.id}`,
          label: c.name,
          searchLabel: `${t.name} › ${c.name}`,
          kind: "category",
          color: c.color,
        });
        for (const s of c.subtitles) {
          list.push({
            value: `sub:${s.id}`,
            label: s.name,
            searchLabel: `${t.name} › ${c.name} › ${s.name}`,
            kind: "subtitle",
            color: c.color,
            isPrimary: s.is_primary,
          });
        }
      }
    }
    return list;
  });

  function defaultTargetKey(): string {
    if (tech.selectedSubtitleId) return `sub:${tech.selectedSubtitleId}`;
    if (tech.selectedCategoryId) return `cat:${tech.selectedCategoryId}`;
    if (tech.selectedTitleId) return `title:${tech.selectedTitleId}`;
    if (tech.tree[0]) return `title:${tech.tree[0].id}`;
    return "";
  }

  function targetKeyFromSnippet(snippet: TechSnippetDto): string {
    if (snippet.category_is_default) return `title:${snippet.title_id}`;
    if (snippet.subtitle_is_default) return `cat:${snippet.category_id}`;
    return `sub:${snippet.subtitle_id}`;
  }

  function applyParsedComfy(raw?: string | null) {
    const parsed = parseComfyDescription(raw);
    comfy.steps = parsed.steps;
    comfy.cfg = parsed.cfg;
    comfy.sampler = parsed.sampler;
    comfy.scheduler = parsed.scheduler;
    comfy.seed = parsed.seed;
    comfy.clipSkip = parsed.clipSkip;
    comfy.extraText = parsed.extraText;
    return parsed;
  }

  function setEditorMode(nextMode: TechEditorMode) {
    if (editorMode.value === nextMode) return;
    if (nextMode === "comfy") {
      applyParsedComfy(form.description);
    } else {
      form.description = buildComfyDescription(comfy);
    }
    editorMode.value = nextMode;
  }

  function getEmptyState(): TechSnippetDraft {
    return {
      target_key: defaultTargetKey(),
      title: "",
      description: "",
      is_favorite: false,
      editorMode: "info",
      comfy: {
        steps: "",
        cfg: "",
        sampler: "",
        scheduler: "",
        seed: "",
        clipSkip: "",
        extraText: "",
      },
      coverAttachment: null,
      blocks: [
        {
          id: null,
          block_type: "code",
          title: "",
          language: "bash",
          content: "",
          is_collapsed: false,
        },
      ],
    };
  }

  function getState(): TechSnippetDraft {
    return {
      target_key: form.target_key,
      title: form.title,
      description: form.description,
      is_favorite: form.is_favorite,
      editorMode: editorMode.value,
      comfy: { ...comfy },
      coverAttachment: coverAttachment.value,
      blocks: blocks.value.map(({ localKey: _k, ...rest }) => ({ ...rest })),
    };
  }

  function applyState(state: TechSnippetDraft) {
    const validTarget = targetOptions.value.some((o) => o.value === state.target_key);
    form.target_key = validTarget ? state.target_key : defaultTargetKey();
    form.title = state.title ?? "";
    form.description = state.description ?? "";
    form.is_favorite = Boolean(state.is_favorite);
    editorMode.value = state.editorMode === "comfy" ? "comfy" : "info";

    comfy.steps = state.comfy?.steps ?? "";
    comfy.cfg = state.comfy?.cfg ?? "";
    comfy.sampler = state.comfy?.sampler ?? "";
    comfy.scheduler = state.comfy?.scheduler ?? "";
    comfy.seed = state.comfy?.seed ?? "";
    comfy.clipSkip = state.comfy?.clipSkip ?? "";
    comfy.extraText = state.comfy?.extraText ?? "";

    coverAttachment.value = state.coverAttachment ?? null;
    blocks.value =
      state.blocks && state.blocks.length > 0
        ? state.blocks.map((b) => ({
            localKey: b.id ?? makeKey(),
            id: b.id ?? null,
            block_type: b.block_type ?? "code",
            title: b.title ?? "",
            language: b.language ?? "",
            content: b.content ?? "",
            is_collapsed: Boolean(b.is_collapsed),
          }))
        : [
            {
              localKey: makeKey(),
              id: null,
              block_type: "code",
              title: "",
              language: "bash",
              content: "",
              is_collapsed: false,
            },
          ];
  }

  const draft = useFormDraft<TechSnippetDraft>({
    storageKey: "kiroku:draft:tech",
    isOpen,
    isEditing: () => getEditingSnippet() !== null,
    getState,
    applyState,
    getEmptyState,
    onClearDraft: () => {
      discardDraftCover();
    },
  });

  function hydrate(snippet: TechSnippetDto | null) {
    resetForSession(snippet?.attachment_id ?? null);

    if (!snippet) {
      const restored = draft.initCreationSession();
      if (restored?.coverAttachment?.id) {
        trackRestoredDraftCover(restored.coverAttachment.id);
      }
      return;
    }

    form.target_key = targetKeyFromSnippet(snippet);
    form.title = snippet.title;
    form.description = snippet.description ?? "";
    form.is_favorite = snippet.is_favorite;

    const parsed = applyParsedComfy(snippet.description);
    editorMode.value =
      parsed.hasComfyMeta || Boolean(snippet.attachment_id) ? "comfy" : "info";

    coverAttachment.value =
      snippet.attachment_id && snippet.cover_path && snippet.cover_thumb_path
        ? {
            id: snippet.attachment_id,
            sha256_hash: "",
            category: "tech",
            relative_path: snippet.cover_path,
            thumb_path: snippet.cover_thumb_path,
            width: null,
            height: null,
            size_bytes: null,
            created_at: snippet.created_at,
          }
        : null;

    if (snippet.blocks.length > 0) {
      blocks.value = snippet.blocks.map((b) => ({
        localKey: b.id,
        id: b.id,
        block_type: b.block_type,
        title: b.title ?? "",
        language: b.language ?? "",
        content: b.content,
        is_collapsed: b.is_collapsed,
      }));
    } else {
      blocks.value = [
        {
          localKey: makeKey(),
          id: null,
          block_type: "code",
          title: "",
          language: "bash",
          content: "",
          is_collapsed: false,
        },
      ];
    }

    draft.initEditSession();
  }

  watch(
    () => [isOpen(), getEditingSnippet()] as const,
    ([open, snip]) => {
      if (open) hydrate(snip);
    },
    { immediate: true },
  );

  function addBlock(type: TechBlockType, title = "") {
    blocks.value.push({
      localKey: makeKey(),
      id: null,
      block_type: type,
      title,
      language: type === "code" ? "bash" : "",
      content: "",
      is_collapsed: false,
    });
  }

  function addPromptTemplate() {
    const isSingleEmptyDefault =
      blocks.value.length === 1 &&
      blocks.value[0].id === null &&
      !blocks.value[0].title.trim() &&
      !blocks.value[0].content.trim();

    if (isSingleEmptyDefault) {
      blocks.value = [];
    }

    addBlock("text", "Positivo");
    addBlock("text", "Negativo");
  }

  function moveBlock(idx: number, delta: -1 | 1) {
    const target = idx + delta;
    if (target < 0 || target >= blocks.value.length) return;
    const next = [...blocks.value];
    [next[idx], next[target]] = [next[target], next[idx]];
    blocks.value = next;
  }

  function removeBlock(idx: number) {
    blocks.value = blocks.value.filter((_, i) => i !== idx);
  }

  async function submit() {
    const target = parseTargetValue(form.target_key);
    if (!target.title_id && !target.category_id && !target.subtitle_id) {
      toast.add({
        severity: "warn",
        summary: "Ubicación requerida",
        detail: "Crea primero al menos un Espacio en el árbol izquierdo.",
        life: 3500,
      });
      return;
    }
    if (!form.title.trim()) {
      toast.add({
        severity: "warn",
        summary: "Título obligatorio",
        detail: "Escribe un título para el snippet.",
        life: 3000,
      });
      return;
    }

    saving.value = true;
    try {
      const finalDescription =
        editorMode.value === "comfy"
          ? opt(buildComfyDescription(comfy))
          : opt(form.description);

      const payload: TechSnippetInput = {
        ...target,
        title: form.title.trim(),
        description: finalDescription,
        is_favorite: form.is_favorite,
        attachment_id: coverAttachment.value?.id ?? null,
        blocks: blocks.value.map((b, idx) => ({
          id: b.id,
          block_type: b.block_type,
          title: opt(b.title),
          language: b.block_type === "code" ? opt(b.language) : null,
          content: b.content,
          is_collapsed: b.is_collapsed,
          position: idx,
        })),
      };

      const editing = getEditingSnippet();
      const saved = await tech.saveSnippet(payload, editing?.id);
      const pendingCover = completeOnSave(saved.id, saved.attachment_id, payload.title);
      draft.clearOnSave();

      toast.add({
        severity: "success",
        summary: editing ? "Snippet actualizado" : "Snippet creado",
        detail: pendingCover
          ? `${payload.title} · Portada procesándose en segundo plano`
          : payload.title,
        life: 2800,
      });
      onSaved();
    } catch (err) {
      toast.add({
        severity: "error",
        summary: "Error guardando snippet",
        detail: err instanceof Error ? err.message : String(err),
        life: 4000,
      });
    } finally {
      saving.value = false;
    }
  }

  return {
    saving,
    editorMode,
    coverAttachment,
    activeUploadJobId,
    blocks,
    form,
    comfy,
    targetOptions,
    isDirty: draft.isDirty,
    draftRestored: draft.draftRestored,
    hasActiveDraft: draft.hasActiveDraft,
    clearDraft: draft.clearDraft,
    requestClose: draft.requestClose,
    setEditorMode,
    addBlock,
    addPromptTemplate,
    moveBlock,
    removeBlock,
    submit,
  };
}
