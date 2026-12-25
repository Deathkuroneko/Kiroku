<script setup lang="ts">
import { computed, ref, watch } from "vue";
import Button from "primevue/button";
import InputText from "primevue/inputtext";
import {
  AlertTriangle,
  CheckSquare,
  Search,
  Square,
  Trash2,
} from "@lucide/vue";

import type {
  BundleDiscardRef,
  BundleImportPreview,
  BundleMissingLocalItem,
  BundleMissingStatus,
} from "@/types/backup";
import { getModuleBadgeMeta } from "@/shared/utils/searchPreview";

type ReconcileMode = "keep_all" | "trash_all" | "custom";
type GroupFilter = "all" | BundleMissingStatus;

const props = defineProps<{
  preview: BundleImportPreview;
  modelValue: BundleDiscardRef[];
}>();

const emit = defineEmits<{
  "update:modelValue": [value: BundleDiscardRef[]];
}>();

const mode = ref<ReconcileMode>("keep_all");
const searchQuery = ref("");
const groupFilter = ref<GroupFilter>("all");
const selectedKeys = ref<Set<string>>(new Set());

const groupTabs: { id: GroupFilter; label: string }[] = [
  { id: "all", label: "Todos" },
  { id: "deleted_in_source", label: "Eliminados en origen" },
  { id: "local_only", label: "Solo en este equipo" },
];

function itemKey(item: Pick<BundleMissingLocalItem, "module" | "entity_id">): string {
  return `${item.module}:${item.entity_id}`;
}

function emitSelectionFromKeys(keys: Set<string>) {
  const refs: BundleDiscardRef[] = props.preview.missing_local_items
    .filter((item) => keys.has(itemKey(item)))
    .map((item) => ({ module: item.module, entity_id: item.entity_id }));
  emit("update:modelValue", refs);
}

function setMode(nextMode: ReconcileMode) {
  mode.value = nextMode;
  if (nextMode === "keep_all") {
    selectedKeys.value = new Set();
    emit("update:modelValue", []);
  } else if (nextMode === "trash_all") {
    const all = new Set(props.preview.missing_local_items.map(itemKey));
    selectedKeys.value = all;
    emitSelectionFromKeys(all);
  } else {
    emitSelectionFromKeys(selectedKeys.value);
  }
}

watch(
  () => props.preview,
  () => {
    mode.value = "keep_all";
    searchQuery.value = "";
    groupFilter.value = "all";
    selectedKeys.value = new Set();
    emit("update:modelValue", []);
  },
);

const filteredItems = computed(() => {
  const q = searchQuery.value.trim().toLowerCase();
  return props.preview.missing_local_items.filter((item) => {
    if (groupFilter.value !== "all" && item.status !== groupFilter.value) {
      return false;
    }
    if (!q) return true;
    return (
      item.title.toLowerCase().includes(q) ||
      item.context_label.toLowerCase().includes(q) ||
      item.module.toLowerCase().includes(q)
    );
  });
});

function toggleItem(item: BundleMissingLocalItem) {
  const next = new Set(selectedKeys.value);
  const key = itemKey(item);
  if (next.has(key)) next.delete(key);
  else next.add(key);
  selectedKeys.value = next;
  emitSelectionFromKeys(next);
}

function markDeletedInSource() {
  const next = new Set(selectedKeys.value);
  for (const item of props.preview.missing_local_items) {
    if (item.status === "deleted_in_source") {
      next.add(itemKey(item));
    }
  }
  selectedKeys.value = next;
  emitSelectionFromKeys(next);
}

function markAll() {
  const next = new Set(props.preview.missing_local_items.map(itemKey));
  selectedKeys.value = next;
  emitSelectionFromKeys(next);
}

function unmarkAll() {
  selectedKeys.value = new Set();
  emit("update:modelValue", []);
}
</script>

<template>
  <div
    class="flex flex-col gap-3 rounded-xl border border-amber-500/35 bg-amber-500/6 p-3.5 text-xs dark:border-amber-500/30 dark:bg-amber-500/8"
  >
    <div class="flex flex-wrap items-start justify-between gap-2">
      <div class="flex items-start gap-2">
        <AlertTriangle class="mt-0.5 h-4 w-4 shrink-0 text-amber-500" />
        <div>
          <p class="font-semibold text-surface-900 dark:text-surface-100">
            Reconciliación de registros locales ausentes ({{ preview.missing_local_items.length }})
          </p>
          <p class="mt-0.5 text-[11px] text-surface-600 dark:text-surface-300">
            <strong>{{ preview.deleted_in_source_count }}</strong> eliminados en origen ·
            <strong>{{ preview.local_only_count }}</strong> solo en este equipo
          </p>
          <p class="mt-0.5 text-[11px] text-surface-500 dark:text-surface-400">
            Los elementos descartados se enviarán a la Papelera (no se eliminan definitivamente).
          </p>
        </div>
      </div>

      <span
        v-if="modelValue.length > 0"
        class="inline-flex items-center gap-1 rounded-full bg-amber-500/15 px-2.5 py-1 text-[11px] font-semibold text-amber-800 dark:text-amber-300"
      >
        <Trash2 class="h-3 w-3 shrink-0" />
        {{ modelValue.length }} a Papelera
      </span>
    </div>

    <!-- 3-Mode Selector -->
    <div class="inline-flex w-fit flex-wrap gap-1.5 rounded-xl border border-surface-200 bg-surface-100/90 p-1 dark:border-surface-800 dark:bg-surface-900">
      <button
        type="button"
        :class="[
          'cursor-pointer rounded-lg px-3 py-1.5 text-xs font-medium transition-all',
          mode === 'keep_all'
            ? 'bg-surface-0 text-primary-600 shadow-xs dark:bg-surface-800 dark:text-primary-300'
            : 'text-surface-600 hover:text-surface-900 dark:text-surface-400 dark:hover:text-surface-100',
        ]"
        @click="setMode('keep_all')"
      >
        Conservar todos
      </button>

      <button
        type="button"
        :class="[
          'cursor-pointer rounded-lg px-3 py-1.5 text-xs font-medium transition-all',
          mode === 'trash_all'
            ? 'bg-surface-0 text-amber-700 shadow-xs dark:bg-surface-800 dark:text-amber-300'
            : 'text-surface-600 hover:text-surface-900 dark:text-surface-400 dark:hover:text-surface-100',
        ]"
        @click="setMode('trash_all')"
      >
        Enviar todos los ausentes a la papelera
      </button>

      <button
        type="button"
        :class="[
          'cursor-pointer rounded-lg px-3 py-1.5 text-xs font-medium transition-all',
          mode === 'custom'
            ? 'bg-surface-0 text-surface-900 shadow-xs dark:bg-surface-800 dark:text-surface-100'
            : 'text-surface-600 hover:text-surface-900 dark:text-surface-400 dark:hover:text-surface-100',
        ]"
        @click="setMode('custom')"
      >
        Decidir individualmente
      </button>
    </div>

    <!-- Individual Picker -->
    <div v-if="mode === 'custom'" class="flex flex-col gap-2.5">
      <div class="flex flex-wrap items-center gap-2">
        <div class="relative min-w-44 flex-1">
          <Search class="pointer-events-none absolute top-1/2 left-2.5 h-3.5 w-3.5 -translate-y-1/2 text-surface-400" />
          <InputText
            v-model="searchQuery"
            size="small"
            placeholder="Filtrar por título o ruta..."
            class="w-full !pl-8 !text-xs"
          />
        </div>

        <div class="inline-flex gap-1 rounded-lg border border-surface-200 bg-surface-0 p-0.5 dark:border-surface-800 dark:bg-surface-900">
          <button
            v-for="tab in groupTabs"
            :key="tab.id"
            type="button"
            :class="[
              'cursor-pointer rounded-md px-2 py-1 text-[11px] font-medium transition-colors',
              groupFilter === tab.id
                ? 'bg-primary-500/15 text-primary-700 dark:text-primary-300'
                : 'text-surface-500 hover:text-surface-900 dark:text-surface-400 dark:hover:text-surface-100',
            ]"
            @click="groupFilter = tab.id"
          >
            {{ tab.label }}
          </button>
        </div>
      </div>

      <div class="flex flex-wrap items-center gap-1.5">
        <Button
          v-if="preview.deleted_in_source_count > 0"
          size="small"
          severity="warn"
          outlined
          label="Marcar eliminados en origen"
          @click="markDeletedInSource"
        />
        <Button size="small" severity="secondary" outlined label="Marcar todos" @click="markAll" />
        <Button size="small" severity="secondary" text label="Desmarcar todos" @click="unmarkAll" />
      </div>

      <div
        class="max-h-64 divide-y divide-surface-200 overflow-y-auto rounded-lg border border-surface-200 bg-surface-0 dark:divide-surface-800 dark:border-surface-800 dark:bg-surface-900"
      >
        <p v-if="filteredItems.length === 0" class="py-6 text-center text-xs text-surface-400">
          No hay elementos que coincidan con el filtro actual.
        </p>
        <button
          v-for="item in filteredItems"
          :key="itemKey(item)"
          type="button"
          class="flex w-full cursor-pointer items-center gap-2.5 px-3 py-2 text-left transition-colors hover:bg-surface-50 dark:hover:bg-surface-800/60"
          @click="toggleItem(item)"
        >
          <CheckSquare
            v-if="selectedKeys.has(itemKey(item))"
            class="h-4 w-4 shrink-0 text-amber-600 dark:text-amber-400"
          />
          <Square v-else class="h-4 w-4 shrink-0 text-surface-400" />

          <div class="min-w-0 flex-1">
            <div class="flex flex-wrap items-center gap-1.5">
              <span
                :class="[
                  'rounded-full border px-1.5 py-0.5 text-[10px] font-semibold uppercase',
                  getModuleBadgeMeta(item.module).badgeClass,
                ]"
              >
                {{ getModuleBadgeMeta(item.module).label }}
              </span>
              <span class="truncate font-semibold text-surface-900 dark:text-surface-100">
                {{ item.title }}
              </span>
            </div>
            <p class="truncate text-[11px] text-surface-500 dark:text-surface-400">
              {{ item.context_label || "Sin contexto" }}
            </p>
          </div>

          <span
            :class="[
              'shrink-0 rounded-full border px-2 py-0.5 text-[10px] font-semibold',
              item.status === 'deleted_in_source'
                ? 'border-rose-500/35 bg-rose-500/12 text-rose-700 dark:text-rose-300'
                : 'border-sky-500/35 bg-sky-500/12 text-sky-700 dark:text-sky-300',
            ]"
          >
            {{ item.status === "deleted_in_source" ? "Eliminado en origen" : "Solo en este equipo" }}
          </span>
        </button>
      </div>
    </div>
  </div>
</template>
