<script setup lang="ts">
import { computed, ref, watch } from "vue";
import Button from "primevue/button";
import InputText from "primevue/inputtext";
import {
  CheckSquare,
  RotateCcw,
  Search,
  ShieldAlert,
  Square,
} from "@lucide/vue";

import type {
  BundleDiscardRef,
  BundleImportPreview,
  BundleIncomingDeletedItem,
} from "@/types/backup";
import { getModuleBadgeMeta } from "@/shared/utils/searchPreview";

type IncomingMode = "skip_all" | "reimport_all" | "custom";

const props = defineProps<{
  preview: BundleImportPreview;
  modelValue: BundleDiscardRef[];
}>();

const emit = defineEmits<{
  "update:modelValue": [value: BundleDiscardRef[]];
}>();

const mode = ref<IncomingMode>("skip_all");
const searchQuery = ref("");
// Keys selected for RECOVERY (checked = recover, unchecked = skip)
const recoverKeys = ref<Set<string>>(new Set());

function itemKey(item: Pick<BundleIncomingDeletedItem, "module" | "entity_id">): string {
  return `${item.module}:${item.entity_id}`;
}

function allSkipRefs(): BundleDiscardRef[] {
  return props.preview.incoming_locally_deleted.map((item) => ({
    module: item.module,
    entity_id: item.entity_id,
  }));
}

function emitSkipFromRecoverKeys(recKeys: Set<string>) {
  const skipped: BundleDiscardRef[] = props.preview.incoming_locally_deleted
    .filter((item) => !recKeys.has(itemKey(item)))
    .map((item) => ({ module: item.module, entity_id: item.entity_id }));
  emit("update:modelValue", skipped);
}

function setMode(nextMode: IncomingMode) {
  mode.value = nextMode;
  if (nextMode === "skip_all") {
    recoverKeys.value = new Set();
    emit("update:modelValue", allSkipRefs());
  } else if (nextMode === "reimport_all") {
    recoverKeys.value = new Set(props.preview.incoming_locally_deleted.map(itemKey));
    emit("update:modelValue", []);
  } else {
    emitSkipFromRecoverKeys(recoverKeys.value);
  }
}

watch(
  () => props.preview,
  () => {
    mode.value = "skip_all";
    searchQuery.value = "";
    recoverKeys.value = new Set();
    emit("update:modelValue", allSkipRefs());
  },
  { immediate: true },
);

const filteredItems = computed(() => {
  const q = searchQuery.value.trim().toLowerCase();
  return props.preview.incoming_locally_deleted.filter((item) => {
    if (!q) return true;
    return (
      item.title.toLowerCase().includes(q) ||
      item.context_label.toLowerCase().includes(q) ||
      item.module.toLowerCase().includes(q)
    );
  });
});

const recoverCount = computed(
  () => Math.max(0, props.preview.incoming_locally_deleted.length - props.modelValue.length),
);

function toggleRecover(item: BundleIncomingDeletedItem) {
  const next = new Set(recoverKeys.value);
  const key = itemKey(item);
  if (next.has(key)) next.delete(key);
  else next.add(key);
  recoverKeys.value = next;
  emitSkipFromRecoverKeys(next);
}

function skipAllCustom() {
  recoverKeys.value = new Set();
  emit("update:modelValue", allSkipRefs());
}

function recoverAllCustom() {
  const all = new Set(props.preview.incoming_locally_deleted.map(itemKey));
  recoverKeys.value = all;
  emit("update:modelValue", []);
}

function formatDeletedAt(iso: string): string {
  try {
    return new Date(iso).toLocaleDateString();
  } catch {
    return iso;
  }
}
</script>

<template>
  <div
    class="flex flex-col gap-3 rounded-xl border border-sky-500/35 bg-sky-500/6 p-3.5 text-xs dark:border-sky-500/30 dark:bg-sky-500/8"
  >
    <div class="flex flex-wrap items-start justify-between gap-2">
      <div class="flex items-start gap-2">
        <ShieldAlert class="mt-0.5 h-4 w-4 shrink-0 text-sky-600 dark:text-sky-400" />
        <div>
          <p class="font-semibold text-surface-900 dark:text-surface-100">
            Registros entrantes ya eliminados en este equipo ({{ preview.incoming_locally_deleted.length }})
          </p>
          <p class="mt-0.5 text-[11px] text-surface-600 dark:text-surface-300">
            Estos registros vienen en el paquete, pero ya los eliminaste en esta PC. Elige si quieres mantenerlos eliminados u omitir su importación, o recuperarlos.
          </p>
        </div>
      </div>

      <div class="flex flex-wrap items-center gap-1.5">
        <span
          v-if="modelValue.length > 0"
          class="inline-flex items-center rounded-full bg-amber-500/15 px-2.5 py-1 text-[11px] font-semibold text-amber-800 dark:text-amber-300"
        >
          {{ modelValue.length }} a omitir
        </span>
        <span
          v-if="recoverCount > 0"
          class="inline-flex items-center gap-1 rounded-full bg-emerald-500/15 px-2.5 py-1 text-[11px] font-semibold text-emerald-800 dark:text-emerald-300"
        >
          <RotateCcw class="h-3 w-3 shrink-0" />
          {{ recoverCount }} a recuperar
        </span>
      </div>
    </div>

    <!-- 3-Mode Selector -->
    <div class="inline-flex w-fit flex-wrap gap-1.5 rounded-xl border border-surface-200 bg-surface-100/90 p-1 dark:border-surface-800 dark:bg-surface-900">
      <button
        type="button"
        :class="[
          'cursor-pointer rounded-lg px-3 py-1.5 text-xs font-medium transition-all',
          mode === 'skip_all'
            ? 'bg-surface-0 text-amber-700 shadow-xs dark:bg-surface-800 dark:text-amber-300'
            : 'text-surface-600 hover:text-surface-900 dark:text-surface-400 dark:hover:text-surface-100',
        ]"
        @click="setMode('skip_all')"
      >
        Omitir todos (no resucitar)
      </button>

      <button
        type="button"
        :class="[
          'cursor-pointer rounded-lg px-3 py-1.5 text-xs font-medium transition-all',
          mode === 'reimport_all'
            ? 'bg-surface-0 text-emerald-700 shadow-xs dark:bg-surface-800 dark:text-emerald-300'
            : 'text-surface-600 hover:text-surface-900 dark:text-surface-400 dark:hover:text-surface-100',
        ]"
        @click="setMode('reimport_all')"
      >
        Reimportar todos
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

        <div class="flex flex-wrap items-center gap-1.5">
          <Button
            size="small"
            severity="warn"
            outlined
            label="Omitir todos"
            @click="skipAllCustom"
          />
          <Button
            size="small"
            severity="success"
            outlined
            label="Recuperar todos"
            @click="recoverAllCustom"
          />
        </div>
      </div>

      <p class="text-[11px] text-surface-500 dark:text-surface-400">
        Marca los registros que quieras <strong>recuperar</strong>. Los desmarcados se <strong>omitirán</strong>.
      </p>

      <div
        class="max-h-64 divide-y divide-surface-200 overflow-y-auto rounded-lg border border-surface-200 bg-surface-0 dark:divide-surface-800 dark:border-surface-800 dark:bg-surface-900"
      >
        <p v-if="filteredItems.length === 0" class="py-6 text-center text-xs text-surface-400">
          No hay elementos que coincidan con la búsqueda.
        </p>
        <button
          v-for="item in filteredItems"
          :key="itemKey(item)"
          type="button"
          class="flex w-full cursor-pointer items-center gap-2.5 px-3 py-2 text-left transition-colors hover:bg-surface-50 dark:hover:bg-surface-800/60"
          @click="toggleRecover(item)"
        >
          <CheckSquare
            v-if="recoverKeys.has(itemKey(item))"
            class="h-4 w-4 shrink-0 text-emerald-600 dark:text-emerald-400"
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
              {{ item.context_label || "Sin contexto" }} · Eliminado el {{ formatDeletedAt(item.local_deleted_at) }}
            </p>
          </div>

          <span
            :class="[
              'shrink-0 rounded-full border px-2 py-0.5 text-[10px] font-semibold',
              recoverKeys.has(itemKey(item))
                ? 'border-emerald-500/35 bg-emerald-500/12 text-emerald-700 dark:text-emerald-300'
                : 'border-amber-500/35 bg-amber-500/12 text-amber-700 dark:text-amber-300',
            ]"
          >
            {{ recoverKeys.has(itemKey(item)) ? "Recuperar" : "Omitir" }}
          </span>
        </button>
      </div>
    </div>
  </div>
</template>
