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

  const { activeUploadJobId, resetForSession, completeOnSave } =
    useDrawerCoverLifecycle("tech", isOpen, coverAttachment);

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

  function hydrate(snippet: TechSnippetDto | null) {
    resetForSession(snippet?.attachment_id ?? null);
    form.target_key = snippet ? targetKeyFromSnippet(snippet) : defaultTargetKey();
    form.title = snippet?.title ?? "";
    form.description = snippet?.description ?? "";
    form.is_favorite = snippet?.is_favorite ?? false;

    const parsed = applyParsedComfy(snippet?.description);
    editorMode.value =
      snippet && (parsed.hasComfyMeta || Boolean(snippet.attachment_id))
        ? "comfy"
        : "info";

    coverAttachment.value =
      snippet?.attachment_id && snippet.cover_path && snippet.cover_thumb_path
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

    if (snippet && snippet.blocks.length > 0) {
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
    setEditorMode,
    addBlock,
    addPromptTemplate,
    moveBlock,
    removeBlock,
    submit,
  };
}
