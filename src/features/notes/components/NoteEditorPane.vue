<script setup lang="ts">
import { computed, nextTick, ref, watch } from "vue";
import { open } from "@tauri-apps/plugin-dialog";
import { useConfirm } from "primevue/useconfirm";
import { useToast } from "primevue/usetoast";
import Button from "primevue/button";
import MultiSelect from "primevue/multiselect";
import Select from "primevue/select";
import {
  ArrowLeft,
  ChevronDown,
  ChevronUp,
  Plus,
  Save,
  Star,
} from "@lucide/vue";

import type { Tag } from "@/types/core";
import type { NoteAttachmentDto, NoteDetailDto } from "@/types/notes";
import { isTauriRuntime, notesUploadImageBytes, notesUploadImagePath } from "@/api";
import { useCoreStore } from "@/stores/useCoreStore";
import { useNotesStore } from "@/stores/useNotesStore";
import ImageLightbox from "@/shared/components/ImageLightbox.vue";
import TagFormDialog from "@/features/settings/components/TagFormDialog.vue";
import NoteFormatToolbar, {
  type NoteEditorViewMode,
} from "@/features/notes/components/NoteFormatToolbar.vue";
import NoteMarkdownPreview from "@/features/notes/components/NoteMarkdownPreview.vue";
import NoteAttachmentsStrip from "@/features/notes/components/NoteAttachmentsStrip.vue";
import {
  applyMarkdownFormat,
  insertAtCursor,
  toggleChecklistItemAtIndex,
  type MarkdownFormatAction,
} from "@/features/notes/utils/markdownEditor";
import { NOTE_IMG_SCHEME } from "@/features/notes/utils/markdownRender";
import {
  buildCleanCopyText,
  runNoteExportDialog,
  type NoteExportFormat,
} from "@/features/notes/utils/noteExport";
import { printNoteAsPdf } from "@/features/notes/utils/notePrint";

const emit = defineEmits<{
  close: [];
}>();

const core = useCoreStore();
const notes = useNotesStore();
const confirm = useConfirm();
const toast = useToast();

const textareaRef = ref<HTMLTextAreaElement | null>(null);
const viewMode = ref<NoteEditorViewMode>("split");
const metaExpanded = ref(true);

const title = ref("");
const content = ref("");
const topicId = ref<string | null>(null);
const subtopicId = ref<string | null>(null);
const tagIds = ref<string[]>([]);
const isFavorite = ref(false);
const attachments = ref<NoteAttachmentDto[]>([]);

const saving = ref(false);
const uploadingImage = ref(false);
const dirty = ref(false);
const tagDialogOpen = ref(false);

const lightboxVisible = ref(false);
const lightboxSrc = ref<string | null>(null);
const lightboxAlt = ref("Imagen de nota");

function hydrateFromNote(note: NoteDetailDto | null) {
  if (note) {
    title.value = note.title;
    content.value = note.content;
    topicId.value = note.topic_id;
    subtopicId.value = note.is_direct_in_topic ? null : note.subtopic_id;
    tagIds.value = note.tags.map((t) => t.id);
    isFavorite.value = note.is_favorite;
    attachments.value = [...note.attachments];
  } else {
    title.value = "";
    content.value = "";
    topicId.value = notes.draftPreset.topicId;
    subtopicId.value = notes.draftPreset.subtopicId;
    tagIds.value = notes.selectedTagId ? [notes.selectedTagId] : [];
    isFavorite.value = false;
    attachments.value = [];
  }
  dirty.value = false;
  notes.editorDirty = false;
}

watch(dirty, (val) => {
  notes.editorDirty = val;
});

watch(
  () => notes.activeNote,
  (note) => {
    hydrateFromNote(note);
  },
  { immediate: true },
);

const topicOptions = computed(() => [
  { id: null as string | null, name: "Sin tema" },
  ...notes.tree.topics.map((t) => ({ id: t.id as string | null, name: t.name })),
]);

const subtopicOptions = computed(() => {
  if (!topicId.value) {
    return [{ id: null as string | null, name: "Sin subtema" }];
  }
  const found = notes.tree.topics.find((t) => t.id === topicId.value);
  return [
    { id: null as string | null, name: "Directo en el tema" },
    ...(found?.subtopics ?? []).map((s) => ({ id: s.id as string | null, name: s.name })),
  ];
});

const tagOptions = computed(() =>
  core.tags.map((t) => ({
    id: t.id,
    label: t.name_en ? `${t.name_es} (${t.name_en})` : t.name_es,
  })),
);

const charCount = computed(() => content.value.length);
const wordCount = computed(() => {
  const trimmed = content.value.trim();
  return trimmed ? trimmed.split(/\s+/).length : 0;
});

const canPrintDraft = computed(
  () =>
    title.value.trim().length > 0 ||
    content.value.trim().length > 0 ||
    attachments.value.length > 0,
);

const draftContextLabel = computed(() => {
  if (!topicId.value) return "Sin tema";
  const topic = notes.tree.topics.find((t) => t.id === topicId.value);
  if (!topic) return "Sin tema";
  if (subtopicId.value) {
    const sub = topic.subtopics.find((s) => s.id === subtopicId.value);
    if (sub) return `${topic.name} › ${sub.name}`;
  }
  return topic.name;
});

const draftSelectedTags = computed(() =>
  core.tags.filter((t) => tagIds.value.includes(t.id)),
);

function handleTopicChange(nextTopicId: string | null) {
  topicId.value = nextTopicId;
  subtopicId.value = null;
  dirty.value = true;
}

function markDirty() {
  dirty.value = true;
}

async function applyEditResult(nextContent: string, selStart: number, selEnd: number) {
  content.value = nextContent;
  dirty.value = true;
  await nextTick();
  const el = textareaRef.value;
  if (el) {
    el.focus();
    el.setSelectionRange(selStart, selEnd);
  }
}

function handleFormat(action: MarkdownFormatAction) {
  const res = applyMarkdownFormat(textareaRef.value, content.value, action);
  void applyEditResult(res.nextContent, res.selStart, res.selEnd);
}

function insertImageMarkdown(att: NoteAttachmentDto) {
  const snippet = `![imagen](${NOTE_IMG_SCHEME}${att.file_path})`;
  const res = insertAtCursor(textareaRef.value, content.value, snippet);
  void applyEditResult(res.nextContent, res.selStart, res.selEnd);
}

async function handleInsertImageFromDisk() {
  if (!isTauriRuntime()) return;
  const selected = await open({
    directory: false,
    multiple: false,
    title: "Seleccionar imagen para la nota",
    filters: [
      {
        name: "Imágenes",
        extensions: ["png", "jpg", "jpeg", "webp", "avif", "gif", "bmp"],
      },
    ],
  });
  if (typeof selected !== "string" || !selected) return;

  uploadingImage.value = true;
  try {
    const att = await notesUploadImagePath(selected, notes.activeNote?.id ?? null);
    attachments.value = [...attachments.value, att];
    insertImageMarkdown(att);
    toast.add({
      severity: "success",
      summary: "Imagen insertada (AVIF)",
      life: 2000,
    });
  } catch (err) {
    toast.add({
      severity: "error",
      summary: "Error procesando imagen",
      detail: err instanceof Error ? err.message : String(err),
      life: 4000,
    });
  } finally {
    uploadingImage.value = false;
  }
}

async function handlePaste(event: ClipboardEvent) {
  if (!isTauriRuntime() || !event.clipboardData) return;
  const items = Array.from(event.clipboardData.items);
  const imageItem = items.find((i) => i.type.startsWith("image/"));
  if (!imageItem) return;

  const blob = imageItem.getAsFile();
  if (!blob) return;
  event.preventDefault();

  uploadingImage.value = true;
  try {
    const buf = await blob.arrayBuffer();
    const bytes = Array.from(new Uint8Array(buf));
    const att = await notesUploadImageBytes(bytes, notes.activeNote?.id ?? null);
    attachments.value = [...attachments.value, att];
    insertImageMarkdown(att);
    toast.add({
      severity: "success",
      summary: "Imagen pegada y optimizada (AVIF)",
      life: 2200,
    });
  } catch (err) {
    toast.add({
      severity: "error",
      summary: "Error pegando imagen",
      detail: err instanceof Error ? err.message : String(err),
      life: 4000,
    });
  } finally {
    uploadingImage.value = false;
  }
}

function handleTextareaKeydown(event: KeyboardEvent) {
  if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "s") {
    event.preventDefault();
    void handleSave();
    return;
  }
  if (event.key === "Tab") {
    event.preventDefault();
    const res = insertAtCursor(textareaRef.value, content.value, "  ");
    void applyEditResult(res.nextContent, res.selStart, res.selEnd);
  }
}

function handleGlobalKeydown(event: KeyboardEvent) {
  if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "s") {
    event.preventDefault();
    void handleSave();
  }
}

function handleToggleChecklist(idx: number) {
  content.value = toggleChecklistItemAtIndex(content.value, idx);
  dirty.value = true;
}

function handleRemoveAttachment(att: NoteAttachmentDto) {
  attachments.value = attachments.value.filter((a) => a.id !== att.id);
  dirty.value = true;
}

async function handleCopyText() {
  try {
    const clean = buildCleanCopyText(title.value, content.value);
    await navigator.clipboard.writeText(clean);
    toast.add({
      severity: "success",
      summary: "Texto copiado al portapapeles",
      life: 2000,
    });
  } catch {
    toast.add({
      severity: "warn",
      summary: "No se pudo copiar el texto",
      life: 2500,
    });
  }
}

async function handleExportNote(format: NoteExportFormat) {
  if (!notes.activeNote) return;
  if (dirty.value) {
    await handleSave();
  }
  if (!notes.activeNote) return;
  await runNoteExportDialog(notes.activeNote.id, notes.activeNote.title, format, toast);
}

async function handlePrintNote() {
  if (!canPrintDraft.value) return;
  try {
    await printNoteAsPdf({
      title: title.value.trim() || "Nota sin título",
      content: content.value,
      contextLabel: draftContextLabel.value,
      updatedAt: notes.activeNote?.updated_at ?? new Date().toISOString(),
      tags: draftSelectedTags.value,
      attachments: attachments.value,
    });
  } catch (err) {
    toast.add({
      severity: "error",
      summary: "Error al preparar la impresión",
      detail: err instanceof Error ? err.message : String(err),
      life: 4000,
    });
  }
}

async function handleTagCreated(createdTag: Tag) {
  await core.loadCoreData();
  if (!tagIds.value.includes(createdTag.id)) {
    tagIds.value = [...tagIds.value, createdTag.id];
    dirty.value = true;
  }
}

async function handleSave() {
  if (!title.value.trim() && !content.value.trim() && attachments.value.length === 0) {
    toast.add({
      severity: "warn",
      summary: "Nota vacía",
      detail: "Escribe un título o algo de contenido antes de guardar.",
      life: 2600,
    });
    return;
  }

  saving.value = true;
  try {
    const saved = await notes.saveNote({
      id: notes.activeNote?.id ?? null,
      topic_id: topicId.value,
      subtopic_id: subtopicId.value,
      title: title.value.trim(),
      content: content.value,
      is_favorite: isFavorite.value,
      tag_ids: tagIds.value,
      attachment_ids: attachments.value.map((a) => a.id),
    });
    title.value = saved.title;
    attachments.value = [...saved.attachments];
    dirty.value = false;
    toast.add({
      severity: "success",
      summary: "Nota guardada",
      detail: saved.title,
      life: 2200,
    });
  } catch (err) {
    toast.add({
      severity: "error",
      summary: "Error guardando nota",
      detail: err instanceof Error ? err.message : String(err),
      life: 4000,
    });
  } finally {
    saving.value = false;
  }
}

function handleBack() {
  if (!dirty.value) {
    emit("close");
    return;
  }
  confirm.require({
    header: "Cambios sin guardar",
    message: "Tienes cambios sin guardar en esta nota. ¿Deseas salir y descartarlos?",
    acceptLabel: "Descartar y salir",
    rejectLabel: "Seguir editando",
    acceptClass: "p-button-danger p-button-sm",
    rejectClass: "p-button-secondary p-button-text p-button-sm",
    accept: () => {
      emit("close");
    },
  });
}

function openLightbox(payload: { src: string; alt: string }) {
  lightboxSrc.value = payload.src;
  lightboxAlt.value = payload.alt;
  lightboxVisible.value = true;
}
</script>

<template>
  <section
    class="flex min-h-[75vh] w-full flex-col overflow-hidden rounded-xl border border-surface-200 bg-surface-0 dark:border-surface-800 dark:bg-surface-900"
    @keydown="handleGlobalKeydown"
  >
    <!-- Compact Document Header -->
    <div class="flex flex-wrap items-center justify-between gap-2 border-b border-surface-200 px-3.5 py-2.5 dark:border-surface-800">
      <div class="flex items-center gap-2">
        <Button
          size="small"
          severity="secondary"
          outlined
          label="Volver"
          @click="handleBack"
        >
          <template #icon>
            <ArrowLeft class="h-3.5 w-3.5 shrink-0" />
          </template>
        </Button>

        <span
          :class="[
            'rounded-full px-2 py-0.5 text-[11px] font-medium',
            dirty
              ? 'bg-amber-500/15 text-amber-700 dark:text-amber-300'
              : 'bg-emerald-500/12 text-emerald-700 dark:text-emerald-300',
          ]"
        >
          {{ dirty ? "Sin guardar" : "Guardado" }}
        </span>
      </div>

      <div class="flex items-center gap-2">
        <button
          type="button"
          class="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-lg border border-surface-200 bg-surface-50 text-surface-500 transition-colors hover:text-amber-500 dark:border-surface-700 dark:bg-surface-800"
          :title="isFavorite ? 'Quitar de favoritos' : 'Marcar como favorito'"
          @click="isFavorite = !isFavorite; markDirty()"
        >
          <Star
            :class="[
              'h-4 w-4',
              isFavorite ? 'fill-amber-400 text-amber-500' : 'text-surface-400',
            ]"
          />
        </button>

        <button
          type="button"
          class="inline-flex h-8 cursor-pointer items-center gap-1 rounded-lg border border-surface-200 bg-surface-50 px-2 text-xs text-surface-600 hover:bg-surface-100 dark:border-surface-700 dark:bg-surface-800 dark:text-surface-300"
          :title="metaExpanded ? 'Ocultar metadatos' : 'Mostrar metadatos'"
          @click="metaExpanded = !metaExpanded"
        >
          <span>Detalles</span>
          <ChevronUp v-if="metaExpanded" class="h-3.5 w-3.5" />
          <ChevronDown v-else class="h-3.5 w-3.5" />
        </button>

        <Button
          size="small"
          label="Guardar"
          :loading="saving"
          @click="handleSave"
        >
          <template #icon>
            <Save class="h-3.5 w-3.5 shrink-0" />
          </template>
        </Button>
      </div>
    </div>

    <!-- Document Title + Collapsible Metadata -->
    <div class="flex flex-col gap-2.5 px-4 py-3">
      <input
        v-model="title"
        type="text"
        placeholder="Título de la nota..."
        class="w-full bg-transparent text-xl font-bold tracking-tight text-surface-900 outline-none placeholder:text-surface-400 dark:text-surface-100 dark:placeholder:text-surface-500"
        @input="markDirty"
      />

      <div
        v-if="metaExpanded"
        class="grid grid-cols-1 gap-2.5 pt-1 sm:grid-cols-2 xl:grid-cols-4"
      >
        <div class="flex flex-col gap-1">
          <label class="text-[11px] font-medium text-surface-500 dark:text-surface-400">
            Tema
          </label>
          <Select
            :model-value="topicId"
            :options="topicOptions"
            option-label="name"
            option-value="id"
            size="small"
            class="w-full !text-xs"
            @update:model-value="handleTopicChange"
          />
        </div>

        <div class="flex flex-col gap-1">
          <label class="text-[11px] font-medium text-surface-500 dark:text-surface-400">
            Subtema
          </label>
          <Select
            v-model="subtopicId"
            :options="subtopicOptions"
            option-label="name"
            option-value="id"
            :disabled="!topicId"
            size="small"
            class="w-full !text-xs"
            @update:model-value="markDirty"
          />
        </div>

        <div class="flex flex-col gap-1 sm:col-span-2">
          <div class="flex items-center justify-between gap-2">
            <label class="text-[11px] font-medium text-surface-500 dark:text-surface-400">
              Tags globales
            </label>
            <Button
              type="button"
              size="small"
              severity="secondary"
              outlined
              label="Nuevo tag"
              class="!py-0.5 !text-[11px]"
              @click="tagDialogOpen = true"
            >
              <template #icon>
                <Plus class="h-3 w-3 shrink-0" />
              </template>
            </Button>
          </div>
          <MultiSelect
            v-model="tagIds"
            :options="tagOptions"
            option-label="label"
            option-value="id"
            filter
            display="chip"
            placeholder="Selecciona tags..."
            empty-message="No hay tags creados"
            empty-filter-message="Sin coincidencias"
            class="w-full !text-xs"
            @update:model-value="markDirty"
          />
        </div>
      </div>
    </div>

    <!-- Format Toolbar -->
    <NoteFormatToolbar
      :view-mode="viewMode"
      :uploading-image="uploadingImage"
      :can-export="Boolean(notes.activeNote)"
      :can-export-zip="Boolean(notes.activeNote && attachments.length > 0)"
      :can-print="canPrintDraft"
      @format="handleFormat"
      @insert-image="handleInsertImageFromDisk"
      @update:view-mode="(m) => (viewMode = m)"
      @copy-text="handleCopyText"
      @export-note="handleExportNote"
      @print-note="handlePrintNote"
    />

    <!-- Main Notepad / Split / Preview Workspace -->
    <div
      :class="[
        'grid min-h-0 flex-1',
        viewMode === 'split'
          ? 'grid-cols-1 divide-y divide-surface-200 lg:grid-cols-2 lg:divide-x lg:divide-y-0 dark:divide-surface-800'
          : 'grid-cols-1',
      ]"
    >
      <textarea
        v-if="viewMode === 'edit' || viewMode === 'split'"
        ref="textareaRef"
        v-model="content"
        placeholder="Escribe aquí en texto plano o Markdown... (Ctrl+V pega imágenes directo como AVIF · Ctrl+S guarda)"
        class="min-h-[24rem] w-full flex-1 resize-none bg-transparent px-5 py-4 font-mono text-sm leading-relaxed text-surface-900 outline-none placeholder:text-surface-400 dark:text-surface-100 dark:placeholder:text-surface-500"
        @input="markDirty"
        @keydown="handleTextareaKeydown"
        @paste="handlePaste"
      />

      <NoteMarkdownPreview
        v-if="viewMode === 'preview' || viewMode === 'split'"
        :content="content"
        @toggle-checklist="handleToggleChecklist"
        @open-image="openLightbox"
      />
    </div>

    <!-- Attachments Strip -->
    <NoteAttachmentsStrip
      :attachments="attachments"
      @open-lightbox="openLightbox"
      @insert-ref="insertImageMarkdown"
      @remove="handleRemoveAttachment"
    />

    <!-- Discreet Notepad Footer -->
    <div
      class="flex flex-wrap items-center justify-between gap-2 border-t border-surface-200 bg-surface-50/70 px-4 py-1.5 text-[11px] text-surface-500 dark:border-surface-800 dark:bg-surface-950/60 dark:text-surface-400"
    >
      <span>
        {{ wordCount }} palabra(s) · {{ charCount }} carácter(es)
      </span>
      <span>
        <kbd class="rounded border border-surface-300 px-1 py-0.5 font-mono text-[10px] dark:border-surface-700">Ctrl+S</kbd>
        Guardar ·
        <kbd class="rounded border border-surface-300 px-1 py-0.5 font-mono text-[10px] dark:border-surface-700">Ctrl+V</kbd>
        Pegar imagen AVIF
      </span>
    </div>

    <ImageLightbox
      v-model:visible="lightboxVisible"
      :src="lightboxSrc"
      :alt="lightboxAlt"
    />

    <TagFormDialog
      v-model:visible="tagDialogOpen"
      :editing-tag="null"
      @saved="handleTagCreated"
    />
  </section>
</template>
