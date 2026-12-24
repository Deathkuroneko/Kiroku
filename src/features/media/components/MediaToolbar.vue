<script setup lang="ts">
import { computed, watch } from "vue";
import { useDebounceFn } from "@vueuse/core";
import Button from "primevue/button";
import InputText from "primevue/inputtext";
import MultiSelect from "primevue/multiselect";
import Select from "primevue/select";
import {
  LayoutGrid,
  List,
  PanelLeftClose,
  PanelLeftOpen,
  Plus,
  RotateCcw,
  Search,
  Trash2,
} from "@lucide/vue";

import { useCoreStore } from "@/stores/useCoreStore";
import { useMediaStore } from "@/stores/useMediaStore";
import {
  MEDIA_SORT_OPTIONS,
  MEDIA_STATUS_OPTIONS,
  MEDIA_SUBTYPE_OPTIONS,
} from "@/features/media/constants/mediaOptions";

const emit = defineEmits<{
  createItem: [];
  openTrash: [];
}>();

const core = useCoreStore();
const media = useMediaStore();

const debouncedSearch = useDebounceFn(() => {
  void media.fetchItems(1);
}, 200);

watch(
  () => media.search,
  () => {
    debouncedSearch();
  },
);

const trashLabel = computed(() =>
  media.trashItems.length > 0 ? `Papelera (${media.trashItems.length})` : "Papelera",
);

function onFilterChange() {
  void media.fetchItems(1);
}
</script>

<template>
  <div class="flex flex-col gap-2.5">
    <!-- Top Row: Scope Breadcrumb + Main Controls -->
    <div class="flex flex-wrap items-center justify-between gap-2.5">
      <div class="flex min-w-0 items-center gap-2">
        <button
          type="button"
          :title="media.treeCollapsed ? 'Expandir panel' : 'Colapsar panel'"
          :aria-label="media.treeCollapsed ? 'Expandir panel' : 'Colapsar panel'"
          class="flex shrink-0 cursor-pointer items-center justify-center rounded-lg border border-surface-300 bg-surface-100 p-1.5 text-surface-700 transition-colors hover:bg-surface-200 dark:border-surface-700 dark:bg-surface-800 dark:text-surface-200 dark:hover:bg-surface-700"
          @click="media.treeCollapsed = !media.treeCollapsed"
        >
          <PanelLeftOpen v-if="media.treeCollapsed" :size="18" />
          <PanelLeftClose v-else :size="18" />
        </button>

        <div class="min-w-0">
          <h2 class="truncate text-base font-semibold tracking-tight text-surface-900 dark:text-surface-100">
            {{ media.activeScopeLabel }}
          </h2>
          <p class="text-[11px] text-surface-500 dark:text-surface-400">
            {{ media.total }} ficha(s)
          </p>
        </div>
      </div>

      <div class="flex flex-wrap items-center gap-2">
        <div
          class="inline-flex items-center rounded-lg border border-surface-200 bg-surface-0 p-0.5 dark:border-surface-700 dark:bg-surface-900"
        >
          <button
            type="button"
            :class="[
              'flex cursor-pointer items-center gap-1 rounded-md px-2.5 py-1 text-xs font-medium transition-colors',
              media.viewMode === 'grid'
                ? 'bg-primary-500 text-white'
                : 'text-surface-600 hover:bg-surface-100 dark:text-surface-300 dark:hover:bg-surface-800',
            ]"
            @click="media.viewMode = 'grid'"
          >
            <LayoutGrid class="h-3.5 w-3.5" />
            <span>Cuadrícula</span>
          </button>
          <button
            type="button"
            :class="[
              'flex cursor-pointer items-center gap-1 rounded-md px-2.5 py-1 text-xs font-medium transition-colors',
              media.viewMode === 'list'
                ? 'bg-primary-500 text-white'
                : 'text-surface-600 hover:bg-surface-100 dark:text-surface-300 dark:hover:bg-surface-800',
            ]"
            @click="media.viewMode = 'list'"
          >
            <List class="h-3.5 w-3.5" />
            <span>Lista</span>
          </button>
        </div>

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

        <Button size="small" label="Nueva ficha" @click="emit('createItem')">
          <template #icon>
            <Plus class="h-3.5 w-3.5 shrink-0" />
          </template>
        </Button>
      </div>
    </div>

    <!-- Search + Filters Row -->
    <div class="flex flex-wrap items-center gap-2">
      <div class="relative min-w-52 flex-1 sm:max-w-xs">
        <Search
          class="pointer-events-none absolute top-1/2 left-3 h-3.5 w-3.5 -translate-y-1/2 text-surface-400"
        />
        <InputText
          v-model="media.search"
          size="small"
          placeholder="Buscar fichas (título, JP/Romaji, estudio, tags)..."
          class="w-full !pl-8 !text-xs"
        />
      </div>

      <Select
        v-model="media.sortBy"
        :options="MEDIA_SORT_OPTIONS"
        option-label="label"
        option-value="value"
        size="small"
        class="!w-40"
        @change="onFilterChange"
      />

      <Select
        v-model="media.subtypeFilter"
        :options="MEDIA_SUBTYPE_OPTIONS"
        option-label="label"
        option-value="value"
        show-clear
        size="small"
        placeholder="Subtipo"
        class="!w-34"
        @change="onFilterChange"
      />

      <Select
        v-model="media.statusFilter"
        :options="MEDIA_STATUS_OPTIONS"
        option-label="label"
        option-value="value"
        show-clear
        size="small"
        placeholder="Estado"
        class="!w-36"
        @change="onFilterChange"
      />

      <MultiSelect
        v-model="media.tagIdsFilter"
        :options="core.tags"
        option-label="name_es"
        option-value="id"
        :filter-fields="['name_es', 'name_en', 'name_jp', 'name_romaji', 'aliases_text']"
        filter
        display="chip"
        :max-selected-labels="2"
        size="small"
        placeholder="Filtrar tags..."
        class="min-w-44 max-w-xs"
        @change="onFilterChange"
      />

      <Button
        v-if="media.hasActiveFilters"
        size="small"
        severity="secondary"
        text
        label="Limpiar filtros"
        @click="media.resetFilters()"
      >
        <template #icon>
          <RotateCcw class="h-3.5 w-3.5 shrink-0" />
        </template>
      </Button>
    </div>
  </div>
</template>
