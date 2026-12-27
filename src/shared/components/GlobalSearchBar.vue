<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { onClickOutside, useDebounceFn, useEventListener } from "@vueuse/core";
import InputText from "primevue/inputtext";
import Select from "primevue/select";
import {
  ArrowRight,
  Code2,
  Film,
  Link2,
  Loader2,
  NotebookPen,
  Search,
  ShieldCheck,
  X,
} from "@lucide/vue";

import { useUiStore } from "@/stores/useUiStore";
import { useSearchStore, type SearchScopeFilter } from "@/stores/useSearchStore";
import { useAssetUrl } from "@/shared/composables/useAssetUrl";
import {
  getModuleBadgeMeta,
  parseTagsPreview,
} from "@/shared/utils/searchPreview";
import TagBadge from "@/shared/components/TagBadge.vue";

const ui = useUiStore();
const search = useSearchStore();
const { resolveAssetUrl } = useAssetUrl();

const containerRef = ref<HTMLElement | null>(null);
const inputWrapRef = ref<HTMLElement | null>(null);
const highlightedIndex = ref(-1);

useEventListener(window, "keydown", (event: KeyboardEvent) => {
  if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "k") {
    event.preventDefault();
    const inputEl = inputWrapRef.value?.querySelector("input");
    if (inputEl) {
      inputEl.focus();
      inputEl.select();
    }
  }
});

const scopeOptions = computed<{ label: string; value: SearchScopeFilter }[]>(() => {
  const base: { label: string; value: SearchScopeFilter }[] = [
    { label: "Todos", value: "all" },
    { label: "Tech", value: "tech" },
    { label: "Media", value: "media" },
    { label: "Recursos", value: "links" },
    { label: "Notas", value: "notes" },
  ];
  if (ui.vaultVisible) {
    base.push({ label: "Vault", value: "vault" });
  }
  return base;
});

const debouncedQuickSearch = useDebounceFn(() => {
  highlightedIndex.value = -1;
  void search.runQuickSearch();
}, 180);

watch(
  () => search.query,
  () => {
    debouncedQuickSearch();
  },
);

watch(
  () => search.moduleFilter,
  () => {
    if (search.query.trim()) {
      void search.runQuickSearch();
      if (ui.activeSection === "search") {
        void search.runFullSearch(1);
      }
    }
  },
);

onClickOutside(containerRef, () => {
  search.isQuickOpen = false;
  highlightedIndex.value = -1;
});

function openFullResults() {
  if (!search.query.trim()) return;
  search.isQuickOpen = false;
  highlightedIndex.value = -1;
  ui.setActiveSection("search");
  void search.runFullSearch(1);
}

function handleKeydown(event: KeyboardEvent) {
  const count = search.quickResults.length;
  if (event.key === "ArrowDown") {
    if (!search.isQuickOpen || count === 0) return;
    event.preventDefault();
    highlightedIndex.value = (highlightedIndex.value + 1) % count;
  } else if (event.key === "ArrowUp") {
    if (!search.isQuickOpen || count === 0) return;
    event.preventDefault();
    highlightedIndex.value = highlightedIndex.value <= 0 ? count - 1 : highlightedIndex.value - 1;
  } else if (event.key === "Escape") {
    search.isQuickOpen = false;
    highlightedIndex.value = -1;
  } else if (event.key === "Enter") {
    event.preventDefault();
    if (highlightedIndex.value >= 0 && highlightedIndex.value < count) {
      search.selectHit(search.quickResults[highlightedIndex.value]);
    } else {
      openFullResults();
    }
  }
}

function handleFocus() {
  if (search.query.trim()) {
    search.isQuickOpen = true;
    if (search.quickResults.length === 0) {
      void search.runQuickSearch();
    }
  }
}

function moduleIcon(module: string) {
  if (module === "tech") return Code2;
  if (module === "media") return Film;
  if (module === "links") return Link2;
  if (module === "notes") return NotebookPen;
  return ShieldCheck;
}
</script>

<template>
  <div ref="containerRef" class="relative flex w-full max-w-xl items-center gap-1.5">
    <Select
      :model-value="search.moduleFilter"
      :options="scopeOptions"
      option-label="label"
      option-value="value"
      size="small"
      class="!w-26 shrink-0"
      @update:model-value="(val: SearchScopeFilter) => search.setModuleFilter(val)"
    />

    <div ref="inputWrapRef" class="relative flex flex-1 items-center">
      <Search
        class="pointer-events-none absolute left-3 h-4 w-4 text-surface-400 dark:text-surface-500"
      />
      <InputText
        v-model="search.query"
        size="small"
        placeholder="Buscar en Kiroku (títulos, tags ES/EN/JP, código)..."
        class="w-full !pr-14 !pl-9 !text-sm"
        @focus="handleFocus"
        @keydown="handleKeydown"
      />
      <Loader2
        v-if="search.loadingQuick"
        class="absolute right-2.5 h-3.5 w-3.5 animate-spin text-surface-400"
      />
      <button
        v-else-if="search.query"
        type="button"
        aria-label="Limpiar búsqueda"
        class="absolute right-2 flex h-5 w-5 cursor-pointer items-center justify-center rounded-full text-surface-400 hover:bg-surface-200 hover:text-surface-700 dark:hover:bg-surface-700 dark:hover:text-surface-200"
        @click="search.clearSearch()"
      >
        <X class="h-3.5 w-3.5" />
      </button>
      <kbd
        v-else
        class="pointer-events-none absolute right-2.5 rounded border border-surface-300 bg-surface-100 px-1.5 py-0.5 font-mono text-[10px] font-medium text-surface-500 dark:border-surface-700 dark:bg-surface-800 dark:text-surface-400"
      >
        Ctrl+K
      </kbd>
    </div>

    <!-- Floating Top 5 Popup -->
    <div
      v-if="search.isQuickOpen && search.query.trim()"
      class="absolute top-full right-0 left-0 z-40 mt-1.5 overflow-hidden rounded-xl border border-surface-200 bg-surface-0 shadow-xl dark:border-surface-700 dark:bg-surface-900"
    >
      <div
        v-if="search.quickResults.length === 0 && !search.loadingQuick"
        class="px-4 py-5 text-center text-xs text-surface-500 dark:text-surface-400"
      >
        Sin coincidencias para "<strong>{{ search.query.trim() }}</strong>"
      </div>

      <ul v-else class="divide-y divide-surface-100 dark:divide-surface-800">
        <li v-for="(hit, idx) in search.quickResults" :key="hit.entity_id">
          <button
            type="button"
            :class="[
              'flex w-full cursor-pointer items-center gap-3 px-3 py-2 text-left transition-colors',
              idx === highlightedIndex
                ? 'bg-primary-500/12 dark:bg-primary-400/15'
                : 'hover:bg-surface-100 dark:hover:bg-surface-800/80',
            ]"
            @mouseenter="highlightedIndex = idx"
            @click="search.selectHit(hit)"
          >
            <!-- Mini Thumbnail or Module Fallback Icon -->
            <div
              class="flex h-10 w-10 shrink-0 items-center justify-center overflow-hidden rounded-lg border border-surface-200 bg-surface-100 dark:border-surface-700 dark:bg-surface-800"
            >
              <img
                v-if="resolveAssetUrl(hit.thumb_path)"
                :src="resolveAssetUrl(hit.thumb_path)!"
                :alt="hit.title_display"
                class="h-full w-full object-cover"
              />
              <component
                :is="moduleIcon(hit.module)"
                v-else
                class="h-4.5 w-4.5 text-surface-400 dark:text-surface-500"
              />
            </div>

            <div class="min-w-0 flex-1">
              <div class="flex items-center gap-2">
                <span class="truncate text-sm font-medium text-surface-900 dark:text-surface-100">
                  {{ hit.title_display }}
                </span>
                <span
                  :class="[
                    'shrink-0 rounded-full border px-1.5 py-0.5 text-[10px] font-semibold uppercase',
                    getModuleBadgeMeta(hit.module).badgeClass,
                  ]"
                >
                  {{ getModuleBadgeMeta(hit.module).label }}
                </span>
              </div>

              <p
                v-if="hit.context_label"
                class="mt-0.5 truncate text-[11px] text-surface-500 dark:text-surface-400"
              >
                {{ hit.context_label }}
              </p>

              <div
                v-if="parseTagsPreview(hit.tags_preview).length > 0"
                class="mt-1 flex flex-wrap items-center gap-1"
              >
                <TagBadge
                  v-for="tag in parseTagsPreview(hit.tags_preview).slice(0, 3)"
                  :key="tag.name"
                  :label="tag.name"
                  :color="tag.color"
                  size="sm"
                />
              </div>
            </div>
          </button>
        </li>
      </ul>

      <button
        type="button"
        class="flex w-full cursor-pointer items-center justify-between border-t border-surface-200 bg-surface-50 px-3.5 py-2 text-xs font-medium text-primary-600 transition-colors hover:bg-surface-100 dark:border-surface-800 dark:bg-surface-950/60 dark:text-primary-300 dark:hover:bg-surface-800"
        @click="openFullResults"
      >
        <span>Ver todos los resultados para "{{ search.query.trim() }}"</span>
        <ArrowRight class="h-3.5 w-3.5" />
      </button>
    </div>
  </div>
</template>
