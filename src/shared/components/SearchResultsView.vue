<script setup lang="ts">
import { computed, onMounted } from "vue";
import { Code2, Film, Link2, Loader2, NotebookPen, Search, ShieldCheck } from "@lucide/vue";

import { useUiStore } from "@/stores/useUiStore";
import { useSearchStore, type SearchScopeFilter } from "@/stores/useSearchStore";
import { useAssetUrl } from "@/shared/composables/useAssetUrl";
import {
  getModuleBadgeMeta,
  parseTagsPreview,
} from "@/shared/utils/searchPreview";
import SmartPaginator from "@/shared/components/SmartPaginator.vue";
import TagBadge from "@/shared/components/TagBadge.vue";

const ui = useUiStore();
const search = useSearchStore();
const { resolveAssetUrl } = useAssetUrl();

const scopeTabs = computed<{ label: string; value: SearchScopeFilter }[]>(() => {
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

function selectScope(scope: SearchScopeFilter) {
  search.setModuleFilter(scope);
  void search.runFullSearch(1);
}

function moduleIcon(module: string) {
  if (module === "tech") return Code2;
  if (module === "media") return Film;
  if (module === "links") return Link2;
  if (module === "notes") return NotebookPen;
  return ShieldCheck;
}

onMounted(() => {
  if (search.query.trim() && search.fullResults.items.length === 0) {
    void search.runFullSearch(search.page);
  }
});
</script>

<template>
  <div class="flex w-full flex-col gap-4">
    <!-- Header + Module Filter -->
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div class="flex items-center gap-3">
        <div
          class="flex h-10 w-10 items-center justify-center rounded-xl bg-primary-500/12 text-primary-600 dark:bg-primary-400/15 dark:text-primary-300"
        >
          <Search class="h-5 w-5" />
        </div>
        <div>
          <h1 class="text-lg font-semibold tracking-tight">Resultados de búsqueda</h1>
          <p class="text-xs text-surface-500 dark:text-surface-400">
            <template v-if="search.query.trim()">
              Consulta: <strong>"{{ search.query.trim() }}"</strong> ·
              {{ search.fullResults.total }} resultado(s)
            </template>
            <template v-else>Escribe en la barra superior para buscar en toda tu biblioteca.</template>
          </p>
        </div>
      </div>

      <div class="flex items-center gap-1 rounded-lg border border-surface-200 bg-surface-0 p-1 dark:border-surface-800 dark:bg-surface-900">
        <button
          v-for="tab in scopeTabs"
          :key="tab.value"
          type="button"
          :class="[
            'cursor-pointer rounded-md px-3 py-1 text-xs font-medium transition-colors',
            search.moduleFilter === tab.value
              ? 'bg-primary-500 text-white'
              : 'text-surface-600 hover:bg-surface-100 dark:text-surface-300 dark:hover:bg-surface-800',
          ]"
          @click="selectScope(tab.value)"
        >
          {{ tab.label }}
        </button>
      </div>
    </div>

    <!-- Loading / Empty / Result List -->
    <div
      v-if="search.loadingFull"
      class="flex items-center justify-center gap-2 rounded-xl border border-surface-200 bg-surface-0 py-14 text-sm text-surface-500 dark:border-surface-800 dark:bg-surface-900"
    >
      <Loader2 class="h-4 w-4 animate-spin" />
      Buscando resultados...
    </div>

    <div
      v-else-if="search.fullResults.items.length === 0"
      class="rounded-xl border border-surface-200 bg-surface-0 px-6 py-12 text-center text-sm text-surface-500 dark:border-surface-800 dark:bg-surface-900 dark:text-surface-400"
    >
      No se encontraron coincidencias con los filtros actuales.
    </div>

    <div
      v-else
      class="divide-y divide-surface-200 overflow-hidden rounded-xl border border-surface-200 bg-surface-0 dark:divide-surface-800 dark:border-surface-800 dark:bg-surface-900"
    >
      <button
        v-for="hit in search.fullResults.items"
        :key="hit.entity_id"
        type="button"
        class="flex w-full cursor-pointer items-center gap-3.5 px-4 py-3 text-left transition-colors hover:bg-surface-50 dark:hover:bg-surface-800/70"
        @click="search.selectHit(hit)"
      >
        <div
          class="flex h-12 w-12 shrink-0 items-center justify-center overflow-hidden rounded-lg border border-surface-200 bg-surface-100 dark:border-surface-700 dark:bg-surface-800"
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
            class="h-5 w-5 text-surface-400 dark:text-surface-500"
          />
        </div>

        <div class="min-w-0 flex-1">
          <div class="flex flex-wrap items-center gap-2">
            <span class="truncate text-sm font-semibold text-surface-900 dark:text-surface-100">
              {{ hit.title_display }}
            </span>
            <span
              :class="[
                'rounded-full border px-2 py-0.5 text-[10px] font-semibold uppercase',
                getModuleBadgeMeta(hit.module).badgeClass,
              ]"
            >
              {{ getModuleBadgeMeta(hit.module).label }}
            </span>
          </div>

          <p
            v-if="hit.context_label"
            class="mt-0.5 truncate text-xs text-surface-500 dark:text-surface-400"
          >
            {{ hit.context_label }}
          </p>

          <div
            v-if="parseTagsPreview(hit.tags_preview).length > 0"
            class="mt-1.5 flex flex-wrap items-center gap-1.5"
          >
            <TagBadge
              v-for="tag in parseTagsPreview(hit.tags_preview)"
              :key="tag.name"
              :label="tag.name"
              :color="tag.color"
              size="sm"
            />
          </div>
        </div>
      </button>
    </div>

    <SmartPaginator
      v-if="search.fullResults.total > 0"
      :total="search.fullResults.total"
      :page="search.page"
      :page-size="search.pageSize"
      @update:page="(p) => search.runFullSearch(p)"
      @update:page-size="(s) => search.setPageSize(s)"
    />
  </div>
</template>
