<script setup lang="ts">
import { useConfirm } from "primevue/useconfirm";
import { useToast } from "primevue/usetoast";
import Button from "primevue/button";
import Dialog from "primevue/dialog";
import { RotateCcw, Trash2 } from "@lucide/vue";

import type { NoteSummaryDto } from "@/types/notes";
import { useNotesStore } from "@/stores/useNotesStore";

defineProps<{
  visible: boolean;
}>();

const emit = defineEmits<{
  "update:visible": [value: boolean];
}>();

const notes = useNotesStore();
const confirm = useConfirm();
const toast = useToast();

function locationOf(note: NoteSummaryDto): string {
  if (note.topic_name && note.subtopic_name) return `${note.topic_name} › ${note.subtopic_name}`;
  return note.topic_name || "Sin tema";
}

function handleEmptyTrash() {
  confirm.require({
    header: "Vaciar papelera de Notas",
    message: `¿Eliminar definitivamente las ${notes.trashItems.length} nota(s) de la papelera junto con sus imágenes no usadas? Esta acción no se puede deshacer.`,
    acceptLabel: "Vaciar papelera",
    rejectLabel: "Cancelar",
    acceptClass: "p-button-danger p-button-sm",
    rejectClass: "p-button-secondary p-button-text p-button-sm",
    accept: async () => {
      try {
        const count = await notes.emptyTrash();
        toast.add({
          severity: "info",
          summary: "Papelera de Notas vaciada",
          detail: `${count} nota(s) eliminadas definitivamente.`,
          life: 3000,
        });
      } catch (err) {
        toast.add({
          severity: "error",
          summary: "Error vaciando papelera",
          detail: err instanceof Error ? err.message : String(err),
          life: 4000,
        });
      }
    },
  });
}

async function handleRestore(note: NoteSummaryDto) {
  try {
    await notes.restoreNote(note.id);
    toast.add({
      severity: "success",
      summary: "Nota restaurada",
      detail: note.title,
      life: 2500,
    });
  } catch (err) {
    toast.add({
      severity: "error",
      summary: "Error restaurando nota",
      detail: err instanceof Error ? err.message : String(err),
      life: 4000,
    });
  }
}

function handleHardDelete(note: NoteSummaryDto) {
  confirm.require({
    header: "Eliminar definitivamente",
    message: `¿Eliminar para siempre "${note.title}"? Esta acción no se puede deshacer.`,
    acceptLabel: "Eliminar",
    rejectLabel: "Cancelar",
    acceptClass: "p-button-danger p-button-sm",
    rejectClass: "p-button-secondary p-button-text p-button-sm",
    accept: async () => {
      try {
        await notes.hardDeleteNote(note.id);
        toast.add({
          severity: "info",
          summary: "Eliminada definitivamente",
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
    },
  });
}
</script>

<template>
  <Dialog
    :visible="visible"
    modal
    header="Papelera de Notas"
    class="w-full max-w-2xl"
    @update:visible="(val: boolean) => emit('update:visible', val)"
  >
    <div
      v-if="notes.trashItems.length === 0"
      class="py-10 text-center text-xs text-surface-500 dark:text-surface-400"
    >
      La papelera de Notas está vacía.
    </div>

    <ul v-else class="divide-y divide-surface-200 dark:divide-surface-800">
      <li
        v-for="note in notes.trashItems"
        :key="note.id"
        class="flex flex-wrap items-center justify-between gap-3 py-3"
      >
        <div class="min-w-0 flex-1">
          <p class="truncate text-sm font-semibold text-surface-900 dark:text-surface-100">
            {{ note.title }}
          </p>
          <p class="truncate text-[11px] text-surface-500 dark:text-surface-400">
            {{ locationOf(note) }}
          </p>
        </div>

        <div class="flex items-center gap-1.5">
          <Button
            size="small"
            severity="secondary"
            outlined
            label="Restaurar"
            @click="handleRestore(note)"
          >
            <template #icon>
              <RotateCcw class="h-3.5 w-3.5 shrink-0" />
            </template>
          </Button>
          <Button
            size="small"
            severity="danger"
            outlined
            label="Eliminar definitivamente"
            @click="handleHardDelete(note)"
          >
            <template #icon>
              <Trash2 class="h-3.5 w-3.5 shrink-0" />
            </template>
          </Button>
        </div>
      </li>
    </ul>

    <template #footer>
      <div class="flex w-full items-center justify-between gap-2 pt-2">
        <span class="text-xs text-surface-500 dark:text-surface-400">
          {{ notes.trashItems.length }} nota(s) en papelera
        </span>
        <Button
          size="small"
          severity="danger"
          label="Vaciar papelera"
          :disabled="notes.trashItems.length === 0"
          @click="handleEmptyTrash"
        >
          <template #icon>
            <Trash2 class="h-3.5 w-3.5 shrink-0" />
          </template>
        </Button>
      </div>
    </template>
  </Dialog>
</template>
