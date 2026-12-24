<script setup lang="ts">
import { useConfirm } from "primevue/useconfirm";
import { useToast } from "primevue/usetoast";
import Button from "primevue/button";
import Dialog from "primevue/dialog";
import { RotateCcw, Trash2 } from "@lucide/vue";

import type { MediaItemDto } from "@/types/media";
import { useMediaStore } from "@/stores/useMediaStore";

defineProps<{
  visible: boolean;
}>();

const emit = defineEmits<{
  "update:visible": [value: boolean];
}>();

const media = useMediaStore();
const confirm = useConfirm();
const toast = useToast();

function handleEmptyTrash() {
  confirm.require({
    header: "Vaciar papelera de Media",
    message: `¿Eliminar definitivamente las ${media.trashItems.length} ficha(s) de la papelera? Esta acción no se puede deshacer.`,
    acceptLabel: "Vaciar papelera",
    rejectLabel: "Cancelar",
    acceptClass: "p-button-danger p-button-sm",
    rejectClass: "p-button-secondary p-button-text p-button-sm",
    accept: async () => {
      try {
        const count = await media.emptyTrash();
        toast.add({
          severity: "info",
          summary: "Papelera de Media vaciada",
          detail: `${count} ficha(s) eliminadas definitivamente.`,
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

async function handleRestore(item: MediaItemDto) {
  try {
    await media.restoreItem(item.id);
    toast.add({
      severity: "success",
      summary: "Ficha restaurada",
      detail: item.title,
      life: 2500,
    });
  } catch (err) {
    toast.add({
      severity: "error",
      summary: "Error restaurando ficha",
      detail: err instanceof Error ? err.message : String(err),
      life: 4000,
    });
  }
}

function handleHardDelete(item: MediaItemDto) {
  confirm.require({
    header: "Eliminar definitivamente",
    message: `¿Eliminar para siempre "${item.title}"? Esta acción no se puede deshacer.`,
    acceptLabel: "Eliminar",
    rejectLabel: "Cancelar",
    acceptClass: "p-button-danger p-button-sm",
    rejectClass: "p-button-secondary p-button-text p-button-sm",
    accept: async () => {
      try {
        await media.permanentlyDelete(item.id);
        toast.add({
          severity: "info",
          summary: "Eliminada definitivamente",
          detail: item.title,
          life: 2500,
        });
      } catch (err) {
        toast.add({
          severity: "error",
          summary: "Error eliminando",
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
    header="Papelera de Media"
    class="w-full max-w-2xl"
    @update:visible="(val: boolean) => emit('update:visible', val)"
  >
    <div
      v-if="media.trashItems.length === 0"
      class="py-10 text-center text-xs text-surface-500 dark:text-surface-400"
    >
      La papelera de Media está vacía.
    </div>

    <ul v-else class="divide-y divide-surface-200 dark:divide-surface-800">
      <li
        v-for="item in media.trashItems"
        :key="item.id"
        class="flex flex-wrap items-center justify-between gap-3 py-3"
      >
        <div class="min-w-0 flex-1">
          <p class="truncate text-sm font-semibold text-surface-900 dark:text-surface-100">
            {{ item.title }}
          </p>
          <p class="truncate text-[11px] text-surface-500 dark:text-surface-400">
            {{ [item.title_name, item.collection_name].filter(Boolean).join(" › ") }}
          </p>
        </div>

        <div class="flex items-center gap-1.5">
          <Button
            size="small"
            severity="secondary"
            outlined
            label="Restaurar"
            @click="handleRestore(item)"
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
            @click="handleHardDelete(item)"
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
          {{ media.trashItems.length }} elemento(s) en papelera
        </span>
        <Button
          size="small"
          severity="danger"
          label="Vaciar papelera"
          :disabled="media.trashItems.length === 0"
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
