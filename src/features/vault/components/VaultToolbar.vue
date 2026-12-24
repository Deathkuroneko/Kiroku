<script setup lang="ts">
import { computed, watch } from "vue";
import { useDebounceFn } from "@vueuse/core";
import Button from "primevue/button";
import InputText from "primevue/inputtext";
import MultiSelect from "primevue/multiselect";
import Select from "primevue/select";
import {
  FolderCheck,
  LayoutGrid,
  List,
  Plus,
  RotateCcw,
  Search,
  Trash2,
} from "@lucide/vue";

import { useCoreStore } from "@/stores/useCoreStore";
import { useVaultStore } from "@/stores/useVaultStore";
import {
  VAULT_EXECUTION_OPTIONS,
  VAULT_SORT_OPTIONS,
  VAULT_STATUS_OPTIONS,
  VAULT_STORAGE_OPTIONS,
} from "@/features/vault/constants/vaultOptions";

const emit = defineEmits<{
  create: [];
  openTrash: [];
  verifyFiles: [];
}>();

const core = useCoreStore();
const vault = useVaultStore();

const debouncedSearch = useDebounceFn(() => {
  void vault.fetchItems(1);
}, 200);

watch(
  () => vault.search,
  () => {
    debouncedSearch();
  },
);

const trashLabel = computed(() =>
  vault.trashItems.length > 0 ? `Papelera (${vault.trashItems.length})` : "Papelera",
);

const extensionOptions = computed(() =>
  vault.extensions.map((ext) => ({ label: ext, value: ext })),
);

function onFilterChange() {
  void vault.fetchItems(1);
}
</script>

<template>
  <div class="flex flex-col gap-2.5">
    <!-- Top Row: Search, Sort, Primary Actions -->
    <div class="flex flex-wrap items-center justify-between gap-2.5">
      <div class="flex min-w-0 flex-1 flex-wrap items-center gap-2">
        <div class="relative min-w-56 flex-1 sm:max-w-sm">
          <Search
            class="pointer-events-none absolute top-1/2 left-3 h-3.5 w-3.5 -translate-y-1/2 text-surface-400"
          />
          <InputText
            v-model="vault.search"
            size="small"
            placeholder="Buscar en Vault (título, JP/Romaji, archivo, tags)..."
            class="w-full !pl-8 !text-xs"
          />
        </div>

        <Select
          v-model="vault.sortBy"
          :options="VAULT_SORT_OPTIONS"
          option-label="label"
          option-value="value"
          size="small"
          class="!w-40"
          @change="onFilterChange"
        />

        <!-- Compact Lista / Galería Mode Toggle -->
        <div
          class="inline-flex items-center rounded-lg border border-surface-200 bg-surface-0 p-0.5 dark:border-surface-700 dark:bg-surface-900"
        >
          <button
            type="button"
            v-tooltip.bottom="'Vista de lista desplegable'"
            :class="[
              'flex cursor-pointer items-center gap-1 rounded-md px-2.5 py-1 text-xs font-medium transition-colors',
              vault.viewMode === 'list'
                ? 'bg-primary-500 text-white'
                : 'text-surface-600 hover:bg-surface-100 dark:text-surface-300 dark:hover:bg-surface-800',
            ]"
            @click="vault.viewMode = 'list'"
          >
            <List class="h-3.5 w-3.5" />
            <span>Lista</span>
          </button>
          <button
            type="button"
            v-tooltip.bottom="'Vista de galería visual'"
            :class="[
              'flex cursor-pointer items-center gap-1 rounded-md px-2.5 py-1 text-xs font-medium transition-colors',
              vault.viewMode === 'gallery'
                ? 'bg-primary-500 text-white'
                : 'text-surface-600 hover:bg-surface-100 dark:text-surface-300 dark:hover:bg-surface-800',
            ]"
            @click="vault.viewMode = 'gallery'"
          >
            <LayoutGrid class="h-3.5 w-3.5" />
            <span>Galería</span>
          </button>
        </div>
      </div>

      <div class="flex flex-wrap items-center gap-2">
        <Button
          size="small"
          severity="secondary"
          outlined
          label="Verificar archivos PC"
          :loading="vault.verifyingFiles"
          @click="emit('verifyFiles')"
        >
          <template #icon>
            <FolderCheck class="h-3.5 w-3.5 shrink-0" />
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

        <Button size="small" label="Nuevo registro" @click="emit('create')">
          <template #icon>
            <Plus class="h-3.5 w-3.5 shrink-0" />
          </template>
        </Button>
      </div>
    </div>

    <!-- Compact Filter Strip -->
    <div class="flex flex-wrap items-center gap-2">
      <Select
        v-model="vault.statusFilter"
        :options="VAULT_STATUS_OPTIONS"
        option-label="label"
        option-value="value"
        show-clear
        size="small"
        placeholder="Estado"
        class="!w-34"
        @change="onFilterChange"
      />

      <Select
        v-model="vault.executionFilter"
        :options="VAULT_EXECUTION_OPTIONS"
        option-label="label"
        option-value="value"
        show-clear
        size="small"
        placeholder="Ejecución"
        class="!w-34"
        @change="onFilterChange"
      />

      <Select
        v-model="vault.storageFilter"
        :options="VAULT_STORAGE_OPTIONS"
        option-label="label"
        option-value="value"
        show-clear
        size="small"
        placeholder="Ubicación"
        class="!w-36"
        @change="onFilterChange"
      />

      <Select
        v-model="vault.storageRootFilter"
        :options="core.storageRoots"
        option-label="name"
        option-value="id"
        show-clear
        size="small"
        placeholder="Raíz"
        class="!w-40"
        @change="onFilterChange"
      />

      <Select
        v-model="vault.fileExtFilter"
        :options="extensionOptions"
        option-label="label"
        option-value="value"
        show-clear
        size="small"
        placeholder="Extensión"
        class="!w-30"
        @change="onFilterChange"
      />

      <MultiSelect
        v-model="vault.tagIdsFilter"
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
        v-if="vault.hasActiveFilters"
        size="small"
        severity="secondary"
        text
        label="Limpiar filtros"
        @click="vault.resetFilters()"
      >
        <template #icon>
          <RotateCcw class="h-3.5 w-3.5 shrink-0" />
        </template>
      </Button>
    </div>
  </div>
</template>
