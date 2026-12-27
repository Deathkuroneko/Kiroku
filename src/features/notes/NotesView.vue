<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import { useConfirm } from "primevue/useconfirm";
import { useToast } from "primevue/usetoast";
import Button from "primevue/button";
import { Loader2, NotebookPen, Plus } from "@lucide/vue";

import type { NoteSubtopicDto, NoteSummaryDto, NoteTopicTreeDto } from "@/types/notes";
import { useNotesStore } from "@/stores/useNotesStore";
import { useSearchStore } from "@/stores/useSearchStore";
import SmartPaginator from "@/shared/components/SmartPaginator.vue";
import NotesTreePanel from "@/features/notes/components/NotesTreePanel.vue";
import NoteTopicDialog from "@/features/notes/components/NoteTopicDialog.vue";
import NotesToolbar from "@/features/notes/components/NotesToolbar.vue";
import NoteListCard from "@/features/notes/components/NoteListCard.vue";
import NoteEditorPane from "@/features/notes/components/NoteEditorPane.vue";
import NoteQuickViewDialog from "@/features/notes/components/NoteQuickViewDialog.vue";
import NotesTrashDialog from "@/features/notes/components/NotesTrashDialog.vue";

const notes = useNotesStore();
const searchStore = useSearchStore();
const confirm = useConfirm();
const toast = useToast();

const topicDialogOpen = ref(false);
const topicDialogMode = ref<"topic" | "subtopic">("topic");
const editingTopic = ref<NoteTopicTreeDto | null>(null);
const editingSubtopic = ref<NoteSubtopicDto | null>(null);
const parentTopicId = ref<string | null>(null);

const trashOpen = ref(false);
const quickViewOpen = ref(false);
const quickViewNoteId = ref<string | null>(null);

const activeHeading = computed(() => {
  if (notes.uncategorizedOnly) return "Sin tema";
  if (notes.selectedSubtopicId && notes.selectedTopicId) {
    const t = notes.tree.topics.find((item) => item.id === notes.selectedTopicId);
    const s = t?.subtopics.find((sub) => sub.id === notes.selectedSubtopicId);
    if (t && s) return `${t.name} › ${s.name}`;
  }
  if (notes.selectedTopicId) {
    const t = notes.tree.topics.find((item) => item.id === notes.selectedTopicId);
    if (t) return notes.directOnly ? `${t.name} (directas)` : t.name;
  }
  return "Todas las notas";
});

function openCreateTopic() {
  topicDialogMode.value = "topic";
  editingTopic.value = null;
  editingSubtopic.value = null;
  parentTopicId.value = null;
  topicDialogOpen.value = true;
}

function openEditTopic(topic: NoteTopicTreeDto) {
  topicDialogMode.value = "topic";
  editingTopic.value = topic;
  editingSubtopic.value = null;
  parentTopicId.value = null;
  topicDialogOpen.value = true;
}

function openCreateSubtopic(topic: NoteTopicTreeDto) {
  topicDialogMode.value = "subtopic";
  editingTopic.value = null;
  editingSubtopic.value = null;
  parentTopicId.value = topic.id;
  topicDialogOpen.value = true;
}

function openEditSubtopic(sub: NoteSubtopicDto) {
  topicDialogMode.value = "subtopic";
  editingTopic.value = null;
  editingSubtopic.value = sub;
  parentTopicId.value = sub.topic_id;
  topicDialogOpen.value = true;
}

function openQuickView(note: NoteSummaryDto) {
  quickViewNoteId.value = note.id;
  quickViewOpen.value = true;
}

function handleQuickSwitchNote(noteId: string) {
  if (notes.isEditorOpen && notes.activeNote?.id === noteId) return;
  if (notes.isEditorOpen && notes.editorDirty) {
    confirm.require({
      header: "Cambios sin guardar",
      message: "Tienes cambios sin guardar en la nota actual. ¿Descartarlos y abrir la otra nota?",
      acceptLabel: "Descartar y cambiar",
      rejectLabel: "Seguir editando",
      acceptClass: "p-button-danger p-button-sm",
      rejectClass: "p-button-secondary p-button-text p-button-sm",
      accept: () => {
        void notes.openNote(noteId);
      },
    });
    return;
  }
  void notes.openNote(noteId);
}

async function handleToggleFavorite(note: NoteSummaryDto) {
  try {
    await notes.toggleFavorite(note.id);
  } catch (err) {
    toast.add({
      severity: "error",
      summary: "Error actualizando favorito",
      detail: err instanceof Error ? err.message : String(err),
      life: 3500,
    });
  }
}

async function handleSoftDelete(note: NoteSummaryDto) {
  try {
    await notes.softDeleteNote(note.id);
    toast.add({
      severity: "info",
      summary: "Enviada a papelera",
      detail: note.title,
      life: 2500,
    });
  } catch (err) {
    toast.add({
      severity: "error",
      summary: "Error eliminando nota",
      detail: err instanceof Error ? err.message : String(err),
      life: 4000,
    });
  }
}

async function consumeSelectedSearchEntity() {
  const sel = searchStore.selectedEntity;
  if (sel && sel.module === "notes") {
    searchStore.selectedEntity = null;
    await notes.focusNoteById(sel.entityId);
  }
}

watch(
  () => searchStore.selectedEntity,
  () => {
    void consumeSelectedSearchEntity();
  },
);

onMounted(async () => {
  await notes.initNotes();
  await consumeSelectedSearchEntity();
});
</script>

<template>
  <div class="flex w-full flex-col gap-4">
    <!-- Header -->
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div class="flex items-center gap-3">
        <div
          class="flex h-10 w-10 items-center justify-center rounded-xl bg-cyan-500/12 text-cyan-600 dark:bg-cyan-400/15 dark:text-cyan-300"
        >
          <NotebookPen class="h-5 w-5" />
        </div>
        <div>
          <h1 class="text-lg font-semibold tracking-tight">
            Notas · <span class="text-primary-600 dark:text-primary-300">{{ activeHeading }}</span>
          </h1>
          <p class="text-xs text-surface-500 dark:text-surface-400">
            Bloc de notas local en Markdown ligero con temas opcionales, checklists interactivos e imágenes AVIF.
          </p>
        </div>
      </div>
    </div>

    <!-- 2-Column Workspace -->
    <div class="flex flex-col items-start gap-4 lg:flex-row">
      <NotesTreePanel
        @create-topic="openCreateTopic"
        @edit-topic="openEditTopic"
        @create-subtopic="openCreateSubtopic"
        @edit-subtopic="openEditSubtopic"
        @select-note="handleQuickSwitchNote"
      />

      <!-- Right Main Pane: Editor OR Paginated List -->
      <div class="flex min-w-0 flex-1 flex-col gap-3">
        <NoteEditorPane
          v-if="notes.isEditorOpen"
          @close="notes.closeEditor()"
        />

        <template v-else>
          <NotesToolbar
            @create-note="notes.startNewNote()"
            @open-trash="trashOpen = true"
          />

          <div
            v-if="notes.loading && notes.items.length === 0"
            class="flex items-center justify-center gap-2 rounded-xl border border-surface-200 bg-surface-0 py-14 text-xs text-surface-500 dark:border-surface-800 dark:bg-surface-900"
          >
            <Loader2 class="h-4 w-4 animate-spin" />
            Cargando notas...
          </div>

          <div
            v-else-if="notes.items.length === 0"
            class="flex flex-col items-center justify-center gap-2.5 rounded-xl border border-dashed border-surface-300 bg-surface-0 px-6 py-12 text-center dark:border-surface-700 dark:bg-surface-900"
          >
            <NotebookPen class="h-8 w-8 text-surface-300 dark:text-surface-600" />
            <p class="text-sm font-medium text-surface-700 dark:text-surface-200">
              {{
                notes.hasActiveFilters
                  ? "Ninguna nota coincide con los filtros actuales"
                  : "Todavía no hay notas aquí"
              }}
            </p>
            <p class="max-w-md text-xs text-surface-500 dark:text-surface-400">
              {{
                notes.hasActiveFilters
                  ? "Prueba limpiando la búsqueda o cambiando los filtros activos."
                  : "Crea apuntes rápidos, checklists o documentación personal con imágenes AVIF y búsqueda instantánea Ctrl+K."
              }}
            </p>
            <div class="pt-1">
              <Button
                v-if="notes.hasActiveFilters"
                size="small"
                severity="secondary"
                outlined
                label="Limpiar filtros"
                @click="notes.resetFilters()"
              />
              <Button
                v-else
                size="small"
                label="Crear primera nota"
                @click="notes.startNewNote()"
              >
                <template #icon>
                  <Plus class="h-3.5 w-3.5 shrink-0" />
                </template>
              </Button>
            </div>
          </div>

          <div v-else class="flex flex-col gap-2">
            <NoteListCard
              v-for="note in notes.items"
              :key="note.id"
              :note="note"
              :highlighted="notes.highlightedId === note.id"
              @quick-view="openQuickView"
              @open="(n) => notes.openNote(n.id)"
              @toggle-favorite="handleToggleFavorite"
              @delete="handleSoftDelete"
            />
          </div>

          <SmartPaginator
            v-if="notes.total > 0"
            :total="notes.total"
            :page="notes.page"
            :page-size="notes.pageSize"
            :page-size-options="[12, 24, 50]"
            @update:page="(p: number) => notes.loadNotes(p)"
            @update:page-size="(s: number) => notes.setPageSize(s)"
          />
        </template>
      </div>
    </div>

    <NoteTopicDialog
      v-model:visible="topicDialogOpen"
      :mode="topicDialogMode"
      :editing-topic="editingTopic"
      :editing-subtopic="editingSubtopic"
      :parent-topic-id="parentTopicId"
    />

    <NoteQuickViewDialog
      v-model:visible="quickViewOpen"
      :note-id="quickViewNoteId"
      @edit="(id) => notes.openNote(id)"
    />

    <NotesTrashDialog v-model:visible="trashOpen" />
  </div>
</template>
