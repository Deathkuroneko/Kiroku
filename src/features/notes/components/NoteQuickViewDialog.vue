<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { useToast } from "primevue/usetoast";
import Button from "primevue/button";
import Dialog from "primevue/dialog";
import Menu from "primevue/menu";
import type { MenuItem } from "primevue/menuitem";
import {
  Archive,
  Copy,
  Download,
  FileCode,
  FileText,
  Folder,
  Loader2,
  Pencil,
  Printer,
  Star,
} from "@lucide/vue";

import type { NoteDetailDto } from "@/types/notes";
import { isTauriRuntime, notesGetById } from "@/api";
import { useNotesStore } from "@/stores/useNotesStore";
import { getTagColorStyle } from "@/shared/constants/tagColors";
import { formatRelativeDateTime } from "@/shared/utils/formatters";
import TagBadge from "@/shared/components/TagBadge.vue";
import ImageLightbox from "@/shared/components/ImageLightbox.vue";
import NoteMarkdownPreview from "@/features/notes/components/NoteMarkdownPreview.vue";
import NoteAttachmentsStrip from "@/features/notes/components/NoteAttachmentsStrip.vue";
import { toggleChecklistItemAtIndex } from "@/features/notes/utils/markdownEditor";
import {
  buildCleanCopyText,
  runNoteExportDialog,
  type NoteExportFormat,
} from "@/features/notes/utils/noteExport";
import { printNoteAsPdf } from "@/features/notes/utils/notePrint";

const props = defineProps<{
  visible: boolean;
  noteId: string | null;
}>();

const emit = defineEmits<{
  "update:visible": [val: boolean];
  edit: [noteId: string];
}>();

const notes = useNotesStore();
const toast = useToast();

const note = ref<NoteDetailDto | null>(null);
const loading = ref(false);
const downloadMenuRef = ref<InstanceType<typeof Menu> | null>(null);

const lightboxVisible = ref(false);
const lightboxSrc = ref<string | null>(null);
const lightboxAlt = ref("Imagen de nota");

async function loadDetail(id: string | null) {
  if (!id || !isTauriRuntime()) {
    note.value = null;
    return;
  }
  loading.value = true;
  try {
    note.value = await notesGetById(id);
  } finally {
    loading.value = false;
  }
}

watch(
  () => [props.visible, props.noteId] as const,
  ([open, id]) => {
    if (open && id) {
      void loadDetail(id);
    } else if (!open) {
      note.value = null;
    }
  },
);

const locationLabel = computed(() => {
  if (!note.value) return "Sin tema";
  if (note.value.topic_name && note.value.subtopic_name) {
    return `${note.value.topic_name} › ${note.value.subtopic_name}`;
  }
  return note.value.topic_name || "Sin tema";
});

const locationBadgeClass = computed(() => {
  if (note.value?.topic_color) {
    return getTagColorStyle(note.value.topic_color).badgeClass;
  }
  return "border-surface-300/80 bg-surface-100 text-surface-600 dark:border-surface-700 dark:bg-surface-800 dark:text-surface-300";
});

const downloadMenuItems = computed<MenuItem[]>(() => {
  const items: MenuItem[] = [
    {
      label: "Texto plano (.txt)",
      lucideIcon: FileText,
      command: () => void handleDownload("txt"),
    },
    {
      label: "Markdown (.md)",
      lucideIcon: FileCode,
      command: () => void handleDownload("md"),
    },
  ];
  if (note.value && note.value.attachments.length > 0) {
    items.push({
      label: "Con imágenes (.zip)",
      lucideIcon: Archive,
      command: () => void handleDownload("zip"),
    });
  }
  items.push(
    { separator: true },
    {
      label: "Imprimir / Guardar como PDF",
      lucideIcon: Printer,
      command: () => void handlePrint(),
    },
  );
  return items;
});

async function handleDownload(format: NoteExportFormat) {
  if (!note.value) return;
  await runNoteExportDialog(note.value.id, note.value.title, format, toast);
}

async function handlePrint() {
  if (!note.value) return;
  try {
    await printNoteAsPdf({
      title: note.value.title,
      content: note.value.content,
      contextLabel: locationLabel.value,
      updatedAt: note.value.updated_at,
      tags: note.value.tags,
      attachments: note.value.attachments,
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

async function handleCopyAll() {
  if (!note.value) return;
  try {
    const clean = buildCleanCopyText(note.value.title, note.value.content);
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

async function handleToggleFavorite() {
  if (!note.value) return;
  const updated = await notes.toggleFavorite(note.value.id);
  if (updated) {
    note.value = updated;
  }
}

async function handleToggleChecklist(idx: number) {
  if (!note.value) return;
  const nextContent = toggleChecklistItemAtIndex(note.value.content, idx);
  note.value = { ...note.value, content: nextContent };
  try {
    const saved = await notes.saveNote({
      id: note.value.id,
      topic_id: note.value.topic_id,
      subtopic_id: note.value.is_direct_in_topic ? null : note.value.subtopic_id,
      title: note.value.title,
      content: nextContent,
      is_favorite: note.value.is_favorite,
      tag_ids: note.value.tags.map((t) => t.id),
      attachment_ids: note.value.attachments.map((a) => a.id),
    });
    note.value = saved;
  } catch (err) {
    toast.add({
      severity: "error",
      summary: "Error guardando checklist",
      detail: err instanceof Error ? err.message : String(err),
      life: 3500,
    });
  }
}

function handleEdit() {
  if (!note.value) return;
  const id = note.value.id;
  emit("update:visible", false);
  emit("edit", id);
}

function openLightbox(payload: { src: string; alt: string }) {
  lightboxSrc.value = payload.src;
  lightboxAlt.value = payload.alt;
  lightboxVisible.value = true;
}
</script>

<template>
  <Dialog
    :visible="visible"
    modal
    header="Vista rápida de nota"
    class="w-full max-w-4xl"
    content-class="!p-0"
    @update:visible="(val: boolean) => emit('update:visible', val)"
  >
    <Menu ref="downloadMenuRef" :model="downloadMenuItems" popup>
      <template #item="{ item, props: itemProps }">
        <a v-bind="itemProps.action" class="flex items-center gap-2 text-xs">
          <component :is="item.lucideIcon" v-if="item.lucideIcon" class="h-3.5 w-3.5 shrink-0" />
          <span>{{ item.label }}</span>
        </a>
      </template>
    </Menu>

    <div v-if="loading" class="flex items-center justify-center gap-2 py-16 text-xs text-surface-500">
      <Loader2 class="h-4 w-4 animate-spin" />
      Cargando nota...
    </div>

    <div v-else-if="note" class="flex max-h-[78vh] flex-col">
      <!-- Top Metadata + Action Bar -->
      <div class="flex flex-col gap-2.5 border-b border-surface-200 px-5 py-3.5 dark:border-surface-800">
        <div class="flex flex-wrap items-start justify-between gap-3">
          <div class="min-w-0 flex-1 space-y-1.5">
            <div class="flex items-center gap-2">
              <button
                type="button"
                class="cursor-pointer rounded p-0.5 text-surface-400 transition-colors hover:text-amber-500"
                :title="note.is_favorite ? 'Quitar de favoritos' : 'Marcar como favorito'"
                @click="handleToggleFavorite"
              >
                <Star
                  :class="[
                    'h-4 w-4',
                    note.is_favorite ? 'fill-amber-400 text-amber-500' : 'text-surface-400',
                  ]"
                />
              </button>
              <h2 class="select-text text-lg font-bold tracking-tight text-surface-900 dark:text-surface-100">
                {{ note.title }}
              </h2>
            </div>

            <div class="flex flex-wrap items-center gap-1.5">
              <span
                :class="[
                  'inline-flex items-center gap-1 rounded-full border px-2 py-0.5 text-[10px] font-medium',
                  locationBadgeClass,
                ]"
              >
                <Folder class="h-2.5 w-2.5 shrink-0" />
                {{ locationLabel }}
              </span>

              <TagBadge
                v-for="tag in note.tags"
                :key="tag.id"
                :tag="tag"
                size="sm"
                show-multilingual-tooltip
              />

              <span class="text-[11px] text-surface-400">
                Actualizada {{ formatRelativeDateTime(note.updated_at) }}
              </span>
            </div>
          </div>

          <div class="flex flex-wrap items-center gap-1.5">
            <Button
              size="small"
              severity="secondary"
              outlined
              label="Copiar todo"
              @click="handleCopyAll"
            >
              <template #icon>
                <Copy class="h-3.5 w-3.5 shrink-0" />
              </template>
            </Button>

            <Button
              size="small"
              severity="secondary"
              outlined
              label="Descargar"
              @click="(e: Event) => downloadMenuRef?.toggle(e)"
            >
              <template #icon>
                <Download class="h-3.5 w-3.5 shrink-0" />
              </template>
            </Button>

            <Button
              size="small"
              label="Editar"
              @click="handleEdit"
            >
              <template #icon>
                <Pencil class="h-3.5 w-3.5 shrink-0" />
              </template>
            </Button>
          </div>
        </div>
      </div>

      <!-- Selectable Reading Body -->
      <div class="min-h-0 flex-1 overflow-y-auto">
        <NoteMarkdownPreview
          :content="note.content"
          @toggle-checklist="handleToggleChecklist"
          @open-image="openLightbox"
        />
      </div>

      <!-- Readonly Attachments Strip -->
      <NoteAttachmentsStrip
        :attachments="note.attachments"
        readonly
        @open-lightbox="openLightbox"
      />
    </div>

    <ImageLightbox
      v-model:visible="lightboxVisible"
      :src="lightboxSrc"
      :alt="lightboxAlt"
    />
  </Dialog>
</template>
