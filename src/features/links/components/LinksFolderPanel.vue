<script setup lang="ts">
import { ref } from "vue";
import { useConfirm } from "primevue/useconfirm";
import { useToast } from "primevue/usetoast";
import Button from "primevue/button";
import Menu from "primevue/menu";
import type { MenuItem } from "primevue/menuitem";
import {
  Folder,
  FolderOpen,
  Inbox,
  Layers,
  MoreHorizontal,
  Plus,
} from "@lucide/vue";

import type { LinkFolderDto } from "@/types/links";
import { useLinksStore } from "@/stores/useLinksStore";
import { getTagColorStyle } from "@/shared/constants/tagColors";

const emit = defineEmits<{
  createFolder: [];
  editFolder: [folder: LinkFolderDto];
}>();

const links = useLinksStore();
const confirm = useConfirm();
const toast = useToast();

const menuRef = ref<InstanceType<typeof Menu> | null>(null);
const activeMenuFolder = ref<LinkFolderDto | null>(null);

const menuItems = ref<MenuItem[]>([
  {
    label: "Editar carpeta",
    command: () => {
      if (activeMenuFolder.value) emit("editFolder", activeMenuFolder.value);
    },
  },
  {
    label: "Eliminar carpeta",
    class: "text-red-500",
    command: () => {
      if (activeMenuFolder.value) confirmDeleteFolder(activeMenuFolder.value);
    },
  },
]);

function openFolderMenu(event: Event, folder: LinkFolderDto) {
  event.stopPropagation();
  activeMenuFolder.value = folder;
  menuRef.value?.toggle(event);
}

function confirmDeleteFolder(folder: LinkFolderDto) {
  confirm.require({
    header: "Eliminar carpeta",
    message: `¿Eliminar la carpeta "${folder.name}"? Los enlaces guardados dentro no se eliminarán y pasarán automáticamente a "Sin carpeta".`,
    acceptLabel: "Eliminar carpeta",
    rejectLabel: "Cancelar",
    acceptClass: "p-button-danger p-button-sm",
    rejectClass: "p-button-secondary p-button-text p-button-sm",
    accept: async () => {
      try {
        const moved = await links.deleteFolder(folder.id);
        toast.add({
          severity: "info",
          summary: "Carpeta eliminada",
          detail:
            moved > 0
              ? `"${folder.name}" eliminada. ${moved} recurso(s) movidos a Sin carpeta.`
              : `"${folder.name}" eliminada.`,
          life: 3200,
        });
      } catch (err) {
        toast.add({
          severity: "error",
          summary: "Error eliminando carpeta",
          detail: err instanceof Error ? err.message : String(err),
          life: 4000,
        });
      }
    },
  });
}

function isAllSelected(): boolean {
  return !links.uncategorizedOnly && links.selectedFolderId === null;
}
</script>

<template>
  <aside
    class="flex w-full shrink-0 flex-col gap-2.5 rounded-xl border border-surface-200 bg-surface-0 p-3 lg:w-64 dark:border-surface-800 dark:bg-surface-900"
  >
    <Menu ref="menuRef" :model="menuItems" popup />

    <div class="flex flex-col gap-1">
      <button
        type="button"
        :class="[
          'flex w-full cursor-pointer items-center justify-between gap-2 rounded-lg px-2.5 py-2 text-left text-xs font-medium transition-colors',
          isAllSelected()
            ? 'bg-primary-500/12 text-primary-600 dark:bg-primary-400/15 dark:text-primary-300'
            : 'text-surface-700 hover:bg-surface-100 dark:text-surface-300 dark:hover:bg-surface-800',
        ]"
        @click="links.selectAllFolder()"
      >
        <span class="flex min-w-0 items-center gap-2">
          <Layers class="h-3.5 w-3.5 shrink-0" />
          <span class="truncate">Todos los recursos</span>
        </span>
        <span
          class="shrink-0 rounded-full bg-surface-100 px-2 py-0.5 text-[10px] font-semibold text-surface-600 dark:bg-surface-800 dark:text-surface-300"
        >
          {{ links.allCount }}
        </span>
      </button>

      <button
        type="button"
        :class="[
          'flex w-full cursor-pointer items-center justify-between gap-2 rounded-lg px-2.5 py-2 text-left text-xs font-medium transition-colors',
          links.uncategorizedOnly
            ? 'bg-primary-500/12 text-primary-600 dark:bg-primary-400/15 dark:text-primary-300'
            : 'text-surface-700 hover:bg-surface-100 dark:text-surface-300 dark:hover:bg-surface-800',
        ]"
        @click="links.selectUncategorized()"
      >
        <span class="flex min-w-0 items-center gap-2">
          <Inbox class="h-3.5 w-3.5 shrink-0" />
          <span class="truncate">Sin carpeta</span>
        </span>
        <span
          class="shrink-0 rounded-full bg-surface-100 px-2 py-0.5 text-[10px] font-semibold text-surface-600 dark:bg-surface-800 dark:text-surface-300"
        >
          {{ links.uncategorizedCount }}
        </span>
      </button>
    </div>

    <div class="border-t border-surface-200 pt-2.5 dark:border-surface-800">
      <p class="mb-1.5 px-2 text-[10px] font-semibold tracking-wider text-surface-400 uppercase dark:text-surface-500">
        Carpetas ({{ links.folders.length }})
      </p>

      <p
        v-if="links.folders.length === 0"
        class="px-2 py-3 text-[11px] text-surface-400 dark:text-surface-500"
      >
        Aún no hay carpetas. Puedes guardar recursos directamente o crear carpetas opcionales.
      </p>

      <ul v-else class="flex max-h-96 flex-col gap-0.5 overflow-y-auto">
        <li
          v-for="folder in links.folders"
          :key="folder.id"
          class="group flex items-center gap-1"
        >
          <button
            type="button"
            :class="[
              'flex min-w-0 flex-1 cursor-pointer items-center justify-between gap-2 rounded-lg px-2.5 py-1.5 text-left text-xs font-medium transition-colors',
              !links.uncategorizedOnly && links.selectedFolderId === folder.id
                ? 'bg-primary-500/12 text-primary-600 dark:bg-primary-400/15 dark:text-primary-300'
                : 'text-surface-700 hover:bg-surface-100 dark:text-surface-300 dark:hover:bg-surface-800',
            ]"
            @click="links.selectFolder(folder.id)"
          >
            <span class="flex min-w-0 items-center gap-2">
              <span
                v-if="folder.color"
                :class="['h-2 w-2 shrink-0 rounded-full', getTagColorStyle(folder.color).dotClass]"
              />
              <FolderOpen
                v-else-if="!links.uncategorizedOnly && links.selectedFolderId === folder.id"
                class="h-3.5 w-3.5 shrink-0 text-primary-500"
              />
              <Folder v-else class="h-3.5 w-3.5 shrink-0 text-surface-400" />
              <span class="truncate">{{ folder.name }}</span>
            </span>

            <span
              class="shrink-0 rounded-full bg-surface-100 px-1.5 py-0.5 text-[10px] font-semibold text-surface-600 dark:bg-surface-800 dark:text-surface-300"
            >
              {{ folder.active_count }}
            </span>
          </button>

          <button
            type="button"
            class="flex h-7 w-7 shrink-0 cursor-pointer items-center justify-center rounded-md text-surface-400 opacity-70 transition-colors hover:bg-surface-100 hover:text-surface-700 group-hover:opacity-100 dark:hover:bg-surface-800 dark:hover:text-surface-200"
            aria-label="Opciones de carpeta"
            @click="openFolderMenu($event, folder)"
          >
            <MoreHorizontal class="h-3.5 w-3.5" />
          </button>
        </li>
      </ul>
    </div>

    <div class="mt-auto border-t border-surface-200 pt-2.5 dark:border-surface-800">
      <Button
        size="small"
        severity="secondary"
        outlined
        fluid
        label="Nueva carpeta"
        @click="emit('createFolder')"
      >
        <template #icon>
          <Plus class="h-3.5 w-3.5 shrink-0" />
        </template>
      </Button>
    </div>
  </aside>
</template>
