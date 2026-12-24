<script setup lang="ts">
import { ref } from "vue";
import { useConfirm } from "primevue/useconfirm";
import { useToast } from "primevue/usetoast";
import Button from "primevue/button";
import Dialog from "primevue/dialog";
import InputText from "primevue/inputtext";
import Menu from "primevue/menu";
import type { MenuItem } from "primevue/menuitem";
import {
  ArrowDown,
  ArrowUp,
  ChevronDown,
  ChevronRight,
  Folder,
  Layers,
  MoreHorizontal,
  Pencil,
  Plus,
  Trash2,
} from "@lucide/vue";

import type { MediaCollectionNode, MediaTitleNode } from "@/types/media";
import { useMediaStore } from "@/stores/useMediaStore";

interface TreeMenuItem extends MenuItem {
  lucideIcon?: typeof Pencil;
  danger?: boolean;
}

const media = useMediaStore();
const confirm = useConfirm();
const toast = useToast();

type ModalMode =
  | { kind: "create-title" }
  | { kind: "edit-title"; title: MediaTitleNode }
  | { kind: "create-col"; titleId: string; titleName: string }
  | { kind: "edit-col"; col: MediaCollectionNode };

const modalOpen = ref(false);
const modalMode = ref<ModalMode>({ kind: "create-title" });
const nameInput = ref("");
const saving = ref(false);

const actionMenuRef = ref<InstanceType<typeof Menu> | null>(null);
const menuItems = ref<TreeMenuItem[]>([]);
const activeMenuNodeId = ref<string | null>(null);

function modalHeader(): string {
  switch (modalMode.value.kind) {
    case "create-title":
      return "Nueva Biblioteca";
    case "edit-title":
      return "Renombrar Biblioteca";
    case "create-col":
      return `Nueva Colección en "${modalMode.value.titleName}"`;
    case "edit-col":
      return "Renombrar Colección";
  }
}

function openCreateTitle() {
  modalMode.value = { kind: "create-title" };
  nameInput.value = "";
  modalOpen.value = true;
}

function openEditTitle(title: MediaTitleNode) {
  modalMode.value = { kind: "edit-title", title };
  nameInput.value = title.name;
  modalOpen.value = true;
}

function openCreateCollection(title: MediaTitleNode) {
  modalMode.value = { kind: "create-col", titleId: title.id, titleName: title.name };
  nameInput.value = "";
  modalOpen.value = true;
}

function openEditCollection(col: MediaCollectionNode) {
  modalMode.value = { kind: "edit-col", col };
  nameInput.value = col.name;
  modalOpen.value = true;
}

async function submitModal() {
  const trimmed = nameInput.value.trim();
  if (!trimmed) return;
  saving.value = true;
  try {
    const mode = modalMode.value;
    if (mode.kind === "create-title") {
      await media.saveTitle(trimmed);
    } else if (mode.kind === "edit-title") {
      await media.saveTitle(trimmed, mode.title.id);
    } else if (mode.kind === "create-col") {
      await media.saveCollection(mode.titleId, trimmed);
    } else {
      await media.saveCollection(mode.col.title_id, trimmed, mode.col.id);
    }
    modalOpen.value = false;
  } catch (err) {
    toast.add({
      severity: "error",
      summary: "Error guardando",
      detail: err instanceof Error ? err.message : String(err),
      life: 4000,
    });
  } finally {
    saving.value = false;
  }
}

function confirmDeleteTitle(title: MediaTitleNode) {
  confirm.require({
    header: "Eliminar biblioteca",
    message: `¿Mover "${title.name}" y sus ${title.item_count} ficha(s) a la papelera?`,
    acceptLabel: "Eliminar",
    rejectLabel: "Cancelar",
    acceptClass: "p-button-danger p-button-sm",
    rejectClass: "p-button-secondary p-button-text p-button-sm",
    accept: async () => {
      await media.deleteTitle(title.id);
      toast.add({ severity: "info", summary: "Biblioteca movida a papelera", detail: title.name, life: 2500 });
    },
  });
}

function confirmDeleteCollection(col: MediaCollectionNode) {
  confirm.require({
    header: "Eliminar colección",
    message: `¿Mover la colección "${col.name}" y sus ${col.item_count} ficha(s) a la papelera?`,
    acceptLabel: "Eliminar",
    rejectLabel: "Cancelar",
    acceptClass: "p-button-danger p-button-sm",
    rejectClass: "p-button-secondary p-button-text p-button-sm",
    accept: async () => {
      await media.deleteCollection(col.id);
      toast.add({ severity: "info", summary: "Colección movida a papelera", detail: col.name, life: 2500 });
    },
  });
}

async function moveTitle(idx: number, delta: -1 | 1) {
  const target = idx + delta;
  if (target < 0 || target >= media.tree.length) return;
  const ids = media.tree.map((t) => t.id);
  [ids[idx], ids[target]] = [ids[target], ids[idx]];
  await media.reorderTitles(ids);
}

async function moveCollection(title: MediaTitleNode, idx: number, delta: -1 | 1) {
  const target = idx + delta;
  if (target < 0 || target >= title.collections.length) return;
  const ids = title.collections.map((c) => c.id);
  [ids[idx], ids[target]] = [ids[target], ids[idx]];
  await media.reorderCollections(title.id, ids);
}

function openNodeMenu(event: Event, nodeId: string, items: TreeMenuItem[]) {
  activeMenuNodeId.value = nodeId;
  menuItems.value = items;
  actionMenuRef.value?.toggle(event);
}

function openTitleMenu(event: Event, title: MediaTitleNode, idx: number) {
  openNodeMenu(event, title.id, [
    { label: "Subir", lucideIcon: ArrowUp, disabled: idx === 0, command: () => void moveTitle(idx, -1) },
    { label: "Bajar", lucideIcon: ArrowDown, disabled: idx === media.tree.length - 1, command: () => void moveTitle(idx, 1) },
    { label: "Editar", lucideIcon: Pencil, command: () => openEditTitle(title) },
    { separator: true },
    { label: "Eliminar", lucideIcon: Trash2, danger: true, command: () => confirmDeleteTitle(title) },
  ]);
}

function openCollectionMenu(event: Event, title: MediaTitleNode, col: MediaCollectionNode, idx: number) {
  openNodeMenu(event, col.id, [
    { label: "Subir", lucideIcon: ArrowUp, disabled: idx === 0, command: () => void moveCollection(title, idx, -1) },
    { label: "Bajar", lucideIcon: ArrowDown, disabled: idx === title.collections.length - 1, command: () => void moveCollection(title, idx, 1) },
    { label: "Editar", lucideIcon: Pencil, command: () => openEditCollection(col) },
    { separator: true },
    { label: "Eliminar", lucideIcon: Trash2, danger: true, command: () => confirmDeleteCollection(col) },
  ]);
}
</script>

<template>
  <aside
    class="flex w-64 shrink-0 flex-col gap-2.5 rounded-xl border border-surface-200 bg-surface-0 p-3 dark:border-surface-800 dark:bg-surface-900"
  >
    <!-- Todo Media -->
    <button
      type="button"
      :class="[
        'flex w-full cursor-pointer items-center justify-between rounded-lg px-2.5 py-2 text-xs font-semibold transition-colors',
        !media.selectedTitleId && !media.selectedCollectionId
          ? 'bg-primary-500/10 text-primary-700 ring-1 ring-primary-500/25 dark:bg-primary-400/12 dark:text-primary-300 dark:ring-primary-400/30'
          : 'text-surface-700 hover:bg-surface-100 dark:text-surface-200 dark:hover:bg-surface-800',
      ]"
      @click="media.selectAll()"
    >
      <span class="flex items-center gap-2">
        <Layers class="h-3.5 w-3.5" />
        Todo Media
      </span>
      <span class="rounded-full bg-surface-200/80 px-2 py-0.5 text-[10px] font-bold dark:bg-surface-800">
        {{ media.totalAllItems }}
      </span>
    </button>

    <!-- Tree List: Biblioteca › Colección -->
    <div class="flex flex-1 flex-col gap-1 overflow-y-auto pr-0.5">
      <p
        v-if="media.tree.length === 0"
        class="px-2 py-4 text-center text-[11px] text-surface-400"
      >
        Crea tu primera biblioteca (ej. Anime, Juegos) para organizar fichas y colecciones.
      </p>

      <div v-for="(title, tIdx) in media.tree" :key="title.id" class="flex flex-col gap-0.5">
        <div
          :class="[
            'group relative flex items-center gap-1 rounded-lg px-1.5 py-1.5 text-xs transition-colors',
            media.selectedTitleId === title.id && !media.selectedCollectionId
              ? 'bg-primary-500/10 font-semibold text-primary-700 ring-1 ring-primary-500/25 dark:bg-primary-400/12 dark:text-primary-300 dark:ring-primary-400/30'
              : 'text-surface-700 hover:bg-surface-100 dark:text-surface-200 dark:hover:bg-surface-800',
          ]"
        >
          <button
            type="button"
            class="flex h-5 w-5 shrink-0 cursor-pointer items-center justify-center rounded text-surface-500 hover:text-surface-800 dark:text-surface-400 dark:hover:text-surface-100"
            @click.stop="media.toggleTitleExpanded(title.id)"
          >
            <ChevronDown v-if="media.expandedTitleIds.includes(title.id)" class="h-3.5 w-3.5" />
            <ChevronRight v-else class="h-3.5 w-3.5" />
          </button>

          <button
            type="button"
            class="flex min-w-0 flex-1 cursor-pointer items-center justify-between gap-1.5 text-left"
            @click="media.selectTitle(title.id)"
          >
            <span class="truncate">{{ title.name }}</span>
            <span class="shrink-0 rounded-full bg-surface-200/70 px-1.5 py-0.5 text-[10px] text-surface-600 dark:bg-surface-800 dark:text-surface-400">
              {{ title.item_count }}
            </span>
          </button>

          <div
            :class="[
              'absolute top-1/2 right-1 -translate-y-1/2 items-center gap-0.5 rounded-lg border border-surface-200 bg-surface-100/95 p-0.5 shadow-xs dark:border-surface-700/80 dark:bg-surface-900/95',
              activeMenuNodeId === title.id ? 'flex' : 'hidden group-hover:flex',
            ]"
          >
            <button
              type="button"
              title="Nueva Colección"
              class="flex h-6 w-6 cursor-pointer items-center justify-center rounded-md text-surface-700 transition-colors hover:bg-surface-200 hover:text-primary-600 dark:text-surface-200 dark:hover:bg-surface-800 dark:hover:text-primary-400"
              @click.stop="openCreateCollection(title)"
            >
              <Plus :size="14" />
            </button>
            <button
              type="button"
              title="Acciones de biblioteca"
              class="flex h-6 w-6 cursor-pointer items-center justify-center rounded-md text-surface-700 transition-colors hover:bg-surface-200 dark:text-surface-200 dark:hover:bg-surface-800"
              @click.stop="openTitleMenu($event, title, tIdx)"
            >
              <MoreHorizontal :size="14" />
            </button>
          </div>
        </div>

        <!-- Collections -->
        <div
          v-if="media.expandedTitleIds.includes(title.id)"
          class="ml-4 flex flex-col gap-0.5 border-l border-surface-300/80 pl-2 dark:border-surface-700/90"
        >
          <div
            v-for="(col, cIdx) in title.collections"
            :key="col.id"
            :class="[
              'group relative flex items-center gap-1 rounded-md px-2 py-1 text-xs transition-colors',
              media.selectedCollectionId === col.id
                ? 'bg-primary-500/10 font-semibold text-primary-700 ring-1 ring-primary-500/25 dark:bg-primary-400/12 dark:text-primary-300 dark:ring-primary-400/30'
                : 'text-surface-600 hover:bg-surface-100 dark:text-surface-400 dark:hover:bg-surface-800 dark:hover:text-surface-200',
            ]"
          >
            <button
              type="button"
              class="flex min-w-0 flex-1 cursor-pointer items-center justify-between gap-1.5 text-left"
              @click="media.selectCollection(title.id, col.id)"
            >
              <span class="flex min-w-0 items-center gap-1.5">
                <Folder class="h-3 w-3 shrink-0 opacity-70" />
                <span class="truncate">{{ col.name }}</span>
              </span>
              <span class="shrink-0 text-[10px] opacity-75">{{ col.item_count }}</span>
            </button>

            <div
              :class="[
                'absolute top-1/2 right-1 -translate-y-1/2 items-center gap-0.5 rounded-lg border border-surface-200 bg-surface-100/95 p-0.5 shadow-xs dark:border-surface-700/80 dark:bg-surface-900/95',
                activeMenuNodeId === col.id ? 'flex' : 'hidden group-hover:flex',
              ]"
            >
              <button
                type="button"
                title="Acciones de colección"
                class="flex h-6 w-6 cursor-pointer items-center justify-center rounded-md text-surface-700 transition-colors hover:bg-surface-200 dark:text-surface-200 dark:hover:bg-surface-800"
                @click.stop="openCollectionMenu($event, title, col, cIdx)"
              >
                <MoreHorizontal :size="14" />
              </button>
            </div>
          </div>
        </div>
      </div>
    </div>

    <div class="border-t border-surface-200 pt-2.5 dark:border-surface-800">
      <Button
        size="small"
        severity="secondary"
        outlined
        label="Nueva Biblioteca"
        class="w-full"
        @click="openCreateTitle"
      >
        <template #icon>
          <Plus class="h-3.5 w-3.5 shrink-0" />
        </template>
      </Button>
    </div>

    <Dialog v-model:visible="modalOpen" modal :header="modalHeader()" class="w-full max-w-sm">
      <form class="flex flex-col gap-3" @submit.prevent="submitModal">
        <InputText v-model="nameInput" size="small" placeholder="Nombre..." autofocus />
        <div class="flex justify-end gap-2">
          <Button type="button" size="small" severity="secondary" text label="Cancelar" @click="modalOpen = false" />
          <Button type="submit" size="small" label="Guardar" :loading="saving" />
        </div>
      </form>
    </Dialog>

    <Menu ref="actionMenuRef" :model="menuItems" popup @hide="activeMenuNodeId = null">
      <template #item="{ item, props }">
        <a
          v-bind="props.action"
          :class="[
            'flex items-center gap-2 text-xs',
            (item as TreeMenuItem).danger ? '!text-rose-600 dark:!text-rose-400' : '',
          ]"
        >
          <component
            :is="(item as TreeMenuItem).lucideIcon"
            v-if="(item as TreeMenuItem).lucideIcon"
            :size="14"
            class="shrink-0"
          />
          <span>{{ item.label }}</span>
        </a>
      </template>
    </Menu>
  </aside>
</template>
