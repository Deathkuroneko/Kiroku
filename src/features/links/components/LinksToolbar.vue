<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { useDebounceFn } from "@vueuse/core";
import Button from "primevue/button";
import InputText from "primevue/inputtext";
import Select from "primevue/select";
import { Plus, RotateCcw, Search, Star, Trash2, X } from "@lucide/vue";

import type { LinkSortBy } from "@/types/links";
import { useCoreStore } from "@/stores/useCoreStore";
import { useLinksStore } from "@/stores/useLinksStore";

const emit = defineEmits<{
  createLink: [];
  openTrash: [];
}>();

const core = useCoreStore();
const links = useLinksStore();

const searchInput = ref(links.search);

const sortOptions: { label: string; value: LinkSortBy }[] = [
  { label: "Recientes", value: "recent" },
  { label: "Título A–Z", value: "title_asc" },
  { label: "Favoritos primero", value: "favorites_first" },
];

const tagOptions = computed(() =>
  core.tags.map((t) => ({
    id: t.id,
    label: t.name_en ? `${t.name_es} (${t.name_en})` : t.name_es,
  })),
);

const debouncedSearch = useDebounceFn((val: string) => {
  links.search = val;
  void links.loadLinks(1);
}, 250);

watch(searchInput, (val) => {
  if (val !== links.search) {
    debouncedSearch(val);
  }
});

watch(
  () => links.search,
  (val) => {
    if (val !== searchInput.value) {
      searchInput.value = val;
    }
  },
);

function handleKindChange(val: string | null) {
  links.selectedKind = val || null;
  void links.loadLinks(1);
}

function handleTagChange(val: string | null) {
  links.selectedTagId = val || null;
  void links.loadLinks(1);
}

function toggleFavoritesOnly() {
  links.favoritesOnly = !links.favoritesOnly;
  void links.loadLinks(1);
}

function handleSortChange(val: LinkSortBy) {
  links.sortBy = val;
  void links.loadLinks(1);
}

function handleResetFilters() {
  searchInput.value = "";
  links.resetFilters();
}
</script>

<template>
  <div
    class="flex flex-col gap-2.5 rounded-xl border border-surface-200 bg-surface-0 p-3 dark:border-surface-800 dark:bg-surface-900"
  >
    <!-- Top Row: Search + Primary Actions -->
    <div class="flex flex-wrap items-center gap-2">
      <div class="relative min-w-52 flex-1">
        <Search
          class="pointer-events-none absolute top-1/2 left-2.5 h-3.5 w-3.5 -translate-y-1/2 text-surface-400"
        />
        <InputText
          v-model="searchInput"
          size="small"
          placeholder="Buscar por título, URL, notas, tipo o tag..."
          class="w-full !pr-7 !pl-8 !text-xs"
        />
        <button
          v-if="searchInput"
          type="button"
          class="absolute top-1/2 right-2 -translate-y-1/2 cursor-pointer text-surface-400 hover:text-surface-700 dark:hover:text-surface-200"
          aria-label="Limpiar búsqueda"
          @click="searchInput = ''"
        >
          <X class="h-3.5 w-3.5" />
        </button>
      </div>

      <div class="flex flex-wrap items-center gap-2">
        <Button
          size="small"
          severity="secondary"
          outlined
          :label="`Papelera (${links.trashItems.length})`"
          @click="emit('openTrash')"
        >
          <template #icon>
            <Trash2 class="h-3.5 w-3.5 shrink-0" />
          </template>
        </Button>

        <Button
          size="small"
          label="Nuevo Recurso"
          @click="emit('createLink')"
        >
          <template #icon>
            <Plus class="h-3.5 w-3.5 shrink-0" />
          </template>
        </Button>
      </div>
    </div>

    <!-- Bottom Row: Compact Filters + Sort -->
    <div class="flex flex-wrap items-center gap-2">
      <Select
        :model-value="links.selectedKind"
        :options="links.kinds"
        show-clear
        size="small"
        placeholder="Tipo"
        class="!w-40 !text-xs"
        @update:model-value="handleKindChange"
      />

      <Select
        :model-value="links.selectedTagId"
        :options="tagOptions"
        option-label="label"
        option-value="id"
        filter
        show-clear
        size="small"
        placeholder="Tag"
        empty-message="No hay tags creados"
        empty-filter-message="Sin coincidencias"
        class="!w-44 !text-xs"
        @update:model-value="handleTagChange"
      />

      <button
        type="button"
        :class="[
          'inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-lg border px-2.5 text-xs font-medium transition-colors',
          links.favoritesOnly
            ? 'border-amber-500/50 bg-amber-500/15 text-amber-700 dark:border-amber-400/40 dark:text-amber-300'
            : 'border-surface-300 bg-surface-0 text-surface-600 hover:bg-surface-100 dark:border-surface-700 dark:bg-surface-900 dark:text-surface-300 dark:hover:bg-surface-800',
        ]"
        @click="toggleFavoritesOnly"
      >
        <Star
          :class="[
            'h-3.5 w-3.5 shrink-0',
            links.favoritesOnly ? 'fill-amber-400 text-amber-500' : 'text-surface-400',
          ]"
        />
        Solo favoritos
      </button>

      <div class="ml-auto flex flex-wrap items-center gap-2">
        <Button
          v-if="links.hasActiveFilters"
          size="small"
          severity="secondary"
          text
          label="Limpiar filtros"
          @click="handleResetFilters"
        >
          <template #icon>
            <RotateCcw class="h-3.5 w-3.5 shrink-0" />
          </template>
        </Button>

        <Select
          :model-value="links.sortBy"
          :options="sortOptions"
          option-label="label"
          option-value="value"
          size="small"
          class="!w-40 !text-xs"
          @update:model-value="handleSortChange"
        />
      </div>
    </div>
  </div>
</template>
