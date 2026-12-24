<script setup lang="ts">
import { computed, watch } from "vue";
import { useDebounceFn } from "@vueuse/core";
import Button from "primevue/button";
import InputText from "primevue/inputtext";
import Select from "primevue/select";
import {
  ChevronsDownUp,
  ChevronsUpDown,
  Images,
  PanelLeftClose,
  PanelLeftOpen,
  Plus,
  Search,
  Star,
  Trash2,
} from "@lucide/vue";

import type { TechSortBy } from "@/types/tech";
import { useTechStore } from "@/stores/useTechStore";

const emit = defineEmits<{
  createSnippet: [];
  openGallery: [];
  openTrash: [];
}>();

const tech = useTechStore();

const sortOptions: { value: TechSortBy; label: string }[] = [
  { value: "updated_desc", label: "Recientes" },
  { value: "position_asc", label: "Orden manual" },
  { value: "favorites_first", label: "Favoritos primero" },
  { value: "title_asc", label: "Título A–Z" },
  { value: "title_desc", label: "Título Z–A" },
];

const debouncedSearch = useDebounceFn(() => {
  void tech.fetchSnippets(1);
}, 200);

watch(
  () => tech.search,
  () => {
    debouncedSearch();
  },
);

const trashLabel = computed(() =>
  tech.trashItems.length > 0 ? `Papelera (${tech.trashItems.length})` : "Papelera",
);

function toggleFavoritesFilter() {
  tech.onlyFavorites = !tech.onlyFavorites;
  void tech.fetchSnippets(1);
}
</script>

<template>
  <div class="flex flex-col gap-2.5">
    <!-- Top Row: Visible Collapse Button + Breadcrumb + Primary Actions -->
    <div class="flex flex-wrap items-center justify-between gap-2.5">
      <div class="flex min-w-0 items-center gap-2.5">
        <button
          type="button"
          :title="tech.treeCollapsed ? 'Expandir panel' : 'Colapsar panel'"
          :aria-label="tech.treeCollapsed ? 'Expandir panel' : 'Colapsar panel'"
          class="flex shrink-0 cursor-pointer items-center justify-center rounded-lg border border-surface-300 bg-surface-100 p-1.5 text-surface-700 transition-colors hover:bg-surface-200 dark:border-surface-700 dark:bg-surface-800 dark:text-surface-200 dark:hover:bg-surface-700"
          @click="tech.treeCollapsed = !tech.treeCollapsed"
        >
          <PanelLeftOpen v-if="tech.treeCollapsed" :size="18" />
          <PanelLeftClose v-else :size="18" />
        </button>

        <div class="min-w-0">
          <h2 class="truncate text-base font-semibold tracking-tight text-surface-900 dark:text-surface-100">
            {{ tech.activeScopeBreadcrumb }}
          </h2>
          <p class="text-[11px] text-surface-500 dark:text-surface-400">
            {{ tech.total }} snippet(s)
          </p>
        </div>
      </div>

      <div class="flex flex-wrap items-center gap-2">
        <Button
          size="small"
          severity="secondary"
          outlined
          label="Galería Tech"
          @click="emit('openGallery')"
        >
          <template #icon>
            <Images class="h-3.5 w-3.5 shrink-0" />
          </template>
        </Button>

        <Button
          size="small"
          severity="secondary"
          outlined
          :label="trashLabel"
          @click="emit('openTrash')"
        >
          <template #icon>
            <Trash2 class="h-3.5 w-3.5 shrink-0" />
          </template>
        </Button>

        <Button size="small" label="Nuevo Snippet" @click="emit('createSnippet')">
          <template #icon>
            <Plus class="h-3.5 w-3.5 shrink-0" />
          </template>
        </Button>
      </div>
    </div>

    <!-- Search + Favorites + Sort Row -->
    <div class="flex flex-wrap items-center gap-2">
      <div class="relative min-w-56 flex-1 sm:max-w-md">
        <Search
          class="pointer-events-none absolute top-1/2 left-3 h-3.5 w-3.5 -translate-y-1/2 text-surface-400"
        />
        <InputText
          v-model="tech.search"
          size="small"
          placeholder="Buscar en snippets, código, comandos o notas..."
          class="w-full !pl-8 !text-xs"
        />
      </div>

      <Button
        size="small"
        :severity="tech.onlyFavorites ? 'warn' : 'secondary'"
        :outlined="!tech.onlyFavorites"
        label="Favoritos"
        @click="toggleFavoritesFilter"
      >
        <template #icon>
          <Star :class="['h-3.5 w-3.5 shrink-0', tech.onlyFavorites ? 'fill-current' : '']" />
        </template>
      </Button>

      <Select
        v-model="tech.sortBy"
        :options="sortOptions"
        option-label="label"
        option-value="value"
        size="small"
        class="!w-44"
        @change="() => void tech.fetchSnippets(1)"
      />

      <Button
        size="small"
        severity="secondary"
        outlined
        :disabled="tech.snippets.length === 0"
        :label="tech.allVisibleExpanded ? 'Contraer todo' : 'Expandir todo'"
        @click="tech.allVisibleExpanded ? tech.collapseAllVisible() : tech.expandAllVisible()"
      >
        <template #icon>
          <ChevronsDownUp v-if="tech.allVisibleExpanded" class="h-3.5 w-3.5 shrink-0" />
          <ChevronsUpDown v-else class="h-3.5 w-3.5 shrink-0" />
        </template>
      </Button>
    </div>
  </div>
</template>
