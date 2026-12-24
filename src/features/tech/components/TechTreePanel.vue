<script setup lang="ts">
import { ref } from "vue";
import { useConfirm } from "primevue/useconfirm";
import { useToast } from "primevue/usetoast";
import Button from "primevue/button";
import Menu from "primevue/menu";
import type { MenuItem } from "primevue/menuitem";
import {
  ArrowDown,
  ArrowUp,
  Bookmark,
  ChevronDown,
  ChevronRight,
  CornerDownRight,
  Layers,
  MoreHorizontal,
  Pencil,
  Plus,
  Trash2,
} from "@lucide/vue";

import type {
  TechCategoryNode,
  TechSubtitleNode,
  TechTitleNode,
} from "@/types/tech";
import { useTechStore } from "@/stores/useTechStore";
import { getTagColorStyle } from "@/shared/constants/tagColors";

export type TechNodeModalTarget =
  | { kind: "create-title" }
  | { kind: "edit-title"; title: TechTitleNode }
  | { kind: "create-category"; title: TechTitleNode }
  | { kind: "edit-category"; category: TechCategoryNode }
  | { kind: "create-subtitle"; category: TechCategoryNode }
  | { kind: "edit-subtitle"; subtitle: TechSubtitleNode };

interface TreeMenuItem extends MenuItem {
  lucideIcon?: typeof Pencil;
  danger?: boolean;
}

const emit = defineEmits<{
  openNodeModal: [target: TechNodeModalTarget];
}>();

const tech = useTechStore();
const confirm = useConfirm();
const toast = useToast();

const actionMenuRef = ref<InstanceType<typeof Menu> | null>(null);
const menuItems = ref<TreeMenuItem[]>([]);
const activeMenuNodeId = ref<string | null>(null);

function confirmDeleteTitle(title: TechTitleNode) {
  confirm.require({
    header: "Eliminar espacio",
    message: `¿Mover "${title.name}" y sus ${title.snippet_count} snippet(s) a la papelera?`,
    acceptLabel: "Eliminar",
    rejectLabel: "Cancelar",
    acceptClass: "p-button-danger p-button-sm",
    rejectClass: "p-button-secondary p-button-text p-button-sm",
    accept: async () => {
      await tech.deleteTitle(title.id);
      toast.add({ severity: "info", summary: "Espacio movido a papelera", detail: title.name, life: 2500 });
    },
  });
}

function confirmDeleteCategory(cat: TechCategoryNode) {
  confirm.require({
    header: "Eliminar sección",
    message: `¿Mover "${cat.name}" y sus ${cat.snippet_count} snippet(s) a la papelera?`,
    acceptLabel: "Eliminar",
    rejectLabel: "Cancelar",
    acceptClass: "p-button-danger p-button-sm",
    rejectClass: "p-button-secondary p-button-text p-button-sm",
    accept: async () => {
      await tech.deleteCategory(cat.id);
      toast.add({ severity: "info", summary: "Sección movida a papelera", detail: cat.name, life: 2500 });
    },
  });
}

function confirmDeleteSubtitle(sub: TechSubtitleNode) {
  confirm.require({
    header: "Eliminar tema",
    message: `¿Mover "${sub.name}" y sus ${sub.snippet_count} snippet(s) a la papelera?`,
    acceptLabel: "Eliminar",
    rejectLabel: "Cancelar",
    acceptClass: "p-button-danger p-button-sm",
    rejectClass: "p-button-secondary p-button-text p-button-sm",
    accept: async () => {
      await tech.deleteSubtitle(sub.id);
      toast.add({ severity: "info", summary: "Tema movido a papelera", detail: sub.name, life: 2500 });
    },
  });
}

async function moveTitle(idx: number, delta: -1 | 1) {
  const target = idx + delta;
  if (target < 0 || target >= tech.tree.length) return;
  const ids = tech.tree.map((t) => t.id);
  [ids[idx], ids[target]] = [ids[target], ids[idx]];
  await tech.reorderTitles(ids);
}

async function moveCategory(title: TechTitleNode, idx: number, delta: -1 | 1) {
  const target = idx + delta;
  if (target < 0 || target >= title.categories.length) return;
  const ids = title.categories.map((c) => c.id);
  [ids[idx], ids[target]] = [ids[target], ids[idx]];
  await tech.reorderCategories(title.id, ids);
}

async function moveSubtitle(cat: TechCategoryNode, idx: number, delta: -1 | 1) {
  const target = idx + delta;
  if (target < 0 || target >= cat.subtitles.length) return;
  const ids = cat.subtitles.map((s) => s.id);
  [ids[idx], ids[target]] = [ids[target], ids[idx]];
  await tech.reorderSubtitles(cat.id, ids);
}

function openNodeMenu(event: Event, nodeId: string, items: TreeMenuItem[]) {
  activeMenuNodeId.value = nodeId;
  menuItems.value = items;
  actionMenuRef.value?.toggle(event);
}

function openTitleMenu(event: Event, title: TechTitleNode, idx: number) {
  openNodeMenu(event, title.id, [
    { label: "Subir", lucideIcon: ArrowUp, disabled: idx === 0, command: () => void moveTitle(idx, -1) },
    { label: "Bajar", lucideIcon: ArrowDown, disabled: idx === tech.tree.length - 1, command: () => void moveTitle(idx, 1) },
    { label: "Editar", lucideIcon: Pencil, command: () => emit("openNodeModal", { kind: "edit-title", title }) },
    { separator: true },
    { label: "Eliminar", lucideIcon: Trash2, danger: true, command: () => confirmDeleteTitle(title) },
  ]);
}

function openCategoryMenu(event: Event, title: TechTitleNode, cat: TechCategoryNode, idx: number) {
  openNodeMenu(event, cat.id, [
    { label: "Subir", lucideIcon: ArrowUp, disabled: idx === 0, command: () => void moveCategory(title, idx, -1) },
    { label: "Bajar", lucideIcon: ArrowDown, disabled: idx === title.categories.length - 1, command: () => void moveCategory(title, idx, 1) },
    { label: "Editar", lucideIcon: Pencil, command: () => emit("openNodeModal", { kind: "edit-category", category: cat }) },
    { separator: true },
    { label: "Eliminar", lucideIcon: Trash2, danger: true, command: () => confirmDeleteCategory(cat) },
  ]);
}

function openSubtitleMenu(event: Event, cat: TechCategoryNode, sub: TechSubtitleNode, idx: number) {
  openNodeMenu(event, sub.id, [
    { label: "Subir", lucideIcon: ArrowUp, disabled: idx === 0, command: () => void moveSubtitle(cat, idx, -1) },
    { label: "Bajar", lucideIcon: ArrowDown, disabled: idx === cat.subtitles.length - 1, command: () => void moveSubtitle(cat, idx, 1) },
    { label: "Editar", lucideIcon: Pencil, command: () => emit("openNodeModal", { kind: "edit-subtitle", subtitle: sub }) },
    { separator: true },
    { label: "Eliminar", lucideIcon: Trash2, danger: true, command: () => confirmDeleteSubtitle(sub) },
  ]);
}
</script>

<template>
  <aside
    class="flex w-68 shrink-0 flex-col gap-2.5 rounded-xl border border-surface-200 bg-surface-0 p-3 dark:border-surface-800 dark:bg-surface-900"
  >
    <!-- Todo Tech -->
    <button
      type="button"
      :class="[
        'flex w-full cursor-pointer items-center justify-between rounded-lg px-2.5 py-2 text-xs font-semibold transition-colors',
        !tech.selectedTitleId && !tech.selectedCategoryId && !tech.selectedSubtitleId
          ? 'bg-primary-500/10 text-primary-700 ring-1 ring-primary-500/25 dark:bg-primary-400/12 dark:text-primary-300 dark:ring-primary-400/30'
          : 'text-surface-700 hover:bg-surface-100 dark:text-surface-200 dark:hover:bg-surface-800',
      ]"
      @click="tech.selectAll()"
    >
      <span class="flex items-center gap-2">
        <Layers class="h-3.5 w-3.5" />
        Todo Tech
      </span>
      <span class="rounded-full bg-surface-200/80 px-2 py-0.5 text-[10px] font-bold dark:bg-surface-800">
        {{ tech.totalAllSnippets }}
      </span>
    </button>

    <!-- 3-Level Hierarchy: Espacio › Sección › Tema -->
    <div class="flex flex-1 flex-col gap-1 overflow-y-auto pr-0.5">
      <p
        v-if="tech.tree.length === 0"
        class="px-2 py-4 text-center text-[11px] text-surface-400"
      >
        Crea tu primer espacio técnico (ej. Rust, Docker, ComfyUI).
      </p>

      <div v-for="(title, tIdx) in tech.tree" :key="title.id" class="flex flex-col gap-0.5">
        <!-- Level 1: Espacio -->
        <div
          :class="[
            'group relative flex items-center gap-1 rounded-lg px-1.5 py-1.5 text-xs transition-colors',
            tech.selectedTitleId === title.id && !tech.selectedCategoryId && !tech.selectedSubtitleId
              ? 'bg-primary-500/10 font-semibold text-primary-700 ring-1 ring-primary-500/25 dark:bg-primary-400/12 dark:text-primary-300 dark:ring-primary-400/30'
              : 'text-surface-800 hover:bg-surface-100 dark:text-surface-100 dark:hover:bg-surface-800',
          ]"
        >
          <button
            type="button"
            class="flex h-5 w-5 shrink-0 cursor-pointer items-center justify-center rounded text-surface-500 hover:text-surface-800 dark:text-surface-400 dark:hover:text-surface-100"
            @click.stop="tech.toggleTitleExpanded(title.id)"
          >
            <ChevronDown v-if="tech.expandedTitleIds.includes(title.id)" class="h-3.5 w-3.5" />
            <ChevronRight v-else class="h-3.5 w-3.5" />
          </button>

          <button
            type="button"
            class="flex min-w-0 flex-1 cursor-pointer items-center justify-between gap-1 text-left"
            @click="tech.selectTitle(title.id)"
          >
            <span class="truncate font-medium">{{ title.name }}</span>
            <span class="shrink-0 rounded-full bg-surface-200/70 px-1.5 py-0.5 text-[10px] text-surface-600 dark:bg-surface-800 dark:text-surface-400">
              {{ title.snippet_count }}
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
              title="Nueva Sección"
              class="flex h-6 w-6 cursor-pointer items-center justify-center rounded-md text-surface-700 transition-colors hover:bg-surface-200 hover:text-primary-600 dark:text-surface-200 dark:hover:bg-surface-800 dark:hover:text-primary-400"
              @click.stop="emit('openNodeModal', { kind: 'create-category', title })"
            >
              <Plus :size="14" />
            </button>
            <button
              type="button"
              title="Acciones de espacio"
              class="flex h-6 w-6 cursor-pointer items-center justify-center rounded-md text-surface-700 transition-colors hover:bg-surface-200 dark:text-surface-200 dark:hover:bg-surface-800"
              @click.stop="openTitleMenu($event, title, tIdx)"
            >
              <MoreHorizontal :size="14" />
            </button>
          </div>
        </div>

        <!-- Level 2: Secciones -->
        <div
          v-if="tech.expandedTitleIds.includes(title.id)"
          class="ml-3.5 flex flex-col gap-1 border-l border-surface-300/80 pl-2 dark:border-surface-700/90"
        >
          <div v-for="(cat, cIdx) in title.categories" :key="cat.id" class="flex flex-col gap-0.5">
            <div
              :class="[
                'group relative flex items-center gap-1 rounded-r-md px-1.5 py-1 text-xs transition-colors',
                tech.selectedCategoryId === cat.id && !tech.selectedSubtitleId
                  ? [
                      getTagColorStyle(cat.color).rowBorderClass,
                      'bg-primary-500/10 font-semibold text-primary-700 ring-1 ring-primary-500/25 dark:bg-primary-400/12 dark:text-primary-300 dark:ring-primary-400/30',
                    ]
                  : [getTagColorStyle(cat.color).rowTintClass, 'text-surface-800 dark:text-surface-200'],
              ]"
            >
              <button
                type="button"
                class="flex h-4 w-4 shrink-0 cursor-pointer items-center justify-center rounded text-surface-500 hover:text-surface-800 dark:text-surface-400 dark:hover:text-surface-100"
                @click.stop="tech.toggleCategoryExpanded(cat.id)"
              >
                <ChevronDown v-if="tech.expandedCategoryIds.includes(cat.id)" class="h-3 w-3" />
                <ChevronRight v-else class="h-3 w-3" />
              </button>

              <span :class="['h-2 w-2 shrink-0 rounded-full', getTagColorStyle(cat.color).dotClass]" />

              <button
                type="button"
                class="flex min-w-0 flex-1 cursor-pointer items-center justify-between gap-1 text-left"
                @click="tech.selectCategory(title.id, cat.id)"
              >
                <span class="truncate">{{ cat.name }}</span>
                <span class="shrink-0 text-[10px] opacity-70">{{ cat.snippet_count }}</span>
              </button>

              <div
                :class="[
                  'absolute top-1/2 right-1 -translate-y-1/2 items-center gap-0.5 rounded-lg border border-surface-200 bg-surface-100/95 p-0.5 shadow-xs dark:border-surface-700/80 dark:bg-surface-900/95',
                  activeMenuNodeId === cat.id ? 'flex' : 'hidden group-hover:flex',
                ]"
              >
                <button
                  type="button"
                  title="Nuevo Tema"
                  class="flex h-6 w-6 cursor-pointer items-center justify-center rounded-md text-surface-700 transition-colors hover:bg-surface-200 hover:text-primary-600 dark:text-surface-200 dark:hover:bg-surface-800 dark:hover:text-primary-400"
                  @click.stop="emit('openNodeModal', { kind: 'create-subtitle', category: cat })"
                >
                  <Plus :size="14" />
                </button>
                <button
                  type="button"
                  title="Acciones de sección"
                  class="flex h-6 w-6 cursor-pointer items-center justify-center rounded-md text-surface-700 transition-colors hover:bg-surface-200 dark:text-surface-200 dark:hover:bg-surface-800"
                  @click.stop="openCategoryMenu($event, title, cat, cIdx)"
                >
                  <MoreHorizontal :size="14" />
                </button>
              </div>
            </div>

            <!-- Level 3: Temas -->
            <div
              v-if="tech.expandedCategoryIds.includes(cat.id)"
              class="ml-3.5 flex flex-col gap-0.5 border-l border-surface-300/80 pl-2 dark:border-surface-700/90"
            >
              <div
                v-for="(sub, sIdx) in cat.subtitles"
                :key="sub.id"
                :class="[
                  'group relative flex items-center gap-1 rounded-md px-1.5 py-1 text-[11px] transition-colors',
                  tech.selectedSubtitleId === sub.id
                    ? 'bg-primary-500/10 font-semibold text-primary-700 ring-1 ring-primary-500/25 dark:bg-primary-400/12 dark:text-primary-300 dark:ring-primary-400/30'
                    : 'text-surface-600 hover:bg-surface-100 dark:text-surface-400 dark:hover:bg-surface-800 dark:hover:text-surface-200',
                ]"
              >
                <button
                  type="button"
                  class="flex min-w-0 flex-1 cursor-pointer items-center justify-between gap-1 text-left"
                  @click="tech.selectSubtitle(title.id, cat.id, sub.id)"
                >
                  <span class="flex min-w-0 items-center gap-1.5">
                    <Bookmark v-if="sub.is_primary" class="h-3 w-3 shrink-0 text-indigo-500 dark:text-indigo-400" />
                    <CornerDownRight v-else class="h-3 w-3 shrink-0 text-sky-400" />
                    <span class="truncate">{{ sub.name }}</span>
                  </span>
                  <span class="shrink-0 text-[10px] opacity-75">{{ sub.snippet_count }}</span>
                </button>

                <div
                  :class="[
                    'absolute top-1/2 right-1 -translate-y-1/2 items-center gap-0.5 rounded-lg border border-surface-200 bg-surface-100/95 p-0.5 shadow-xs dark:border-surface-700/80 dark:bg-surface-900/95',
                    activeMenuNodeId === sub.id ? 'flex' : 'hidden group-hover:flex',
                  ]"
                >
                  <button
                    type="button"
                    title="Acciones de tema"
                    class="flex h-6 w-6 cursor-pointer items-center justify-center rounded-md text-surface-700 transition-colors hover:bg-surface-200 dark:text-surface-200 dark:hover:bg-surface-800"
                    @click.stop="openSubtitleMenu($event, cat, sub, sIdx)"
                  >
                    <MoreHorizontal :size="14" />
                  </button>
                </div>
              </div>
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
        label="Nuevo Espacio"
        class="w-full"
        @click="emit('openNodeModal', { kind: 'create-title' })"
      >
        <template #icon>
          <Plus class="h-3.5 w-3.5 shrink-0" />
        </template>
      </Button>
    </div>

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
