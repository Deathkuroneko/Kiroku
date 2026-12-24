import { ref, watch } from "vue";
import { defineStore } from "pinia";
import type { PageResponse } from "@/types/common";
import type { SearchHit, SearchModule } from "@/types/search";
import { isTauriRuntime, searchPaginated, searchQuickTop5 } from "@/api";
import { useUiStore } from "@/stores/useUiStore";

export type SearchScopeFilter = "all" | SearchModule;

export interface SelectedSearchEntity {
  module: SearchModule;
  entityId: string;
}

function emptyPage(pageSize: number): PageResponse<SearchHit> {
  return {
    items: [],
    total: 0,
    page: 1,
    page_size: pageSize,
    total_pages: 0,
  };
}

export const useSearchStore = defineStore("search", () => {
  const ui = useUiStore();

  const query = ref("");
  const moduleFilter = ref<SearchScopeFilter>("all");
  const quickResults = ref<SearchHit[]>([]);
  const isQuickOpen = ref(false);
  const page = ref(1);
  const pageSize = ref(20);
  const fullResults = ref<PageResponse<SearchHit>>(emptyPage(pageSize.value));
  const loadingQuick = ref(false);
  const loadingFull = ref(false);
  const selectedEntity = ref<SelectedSearchEntity | null>(null);

  let quickSeq = 0;
  let fullSeq = 0;

  watch(
    () => ui.vaultVisible,
    (visible) => {
      if (visible) return;

      if (moduleFilter.value === "vault") {
        moduleFilter.value = "all";
      }
      quickResults.value = quickResults.value.filter((h) => h.module !== "vault");
      if (fullResults.value.items.some((h) => h.module === "vault")) {
        const filtered = fullResults.value.items.filter((h) => h.module !== "vault");
        const removed = fullResults.value.items.length - filtered.length;
        const nextTotal = Math.max(0, fullResults.value.total - removed);
        fullResults.value = {
          ...fullResults.value,
          items: filtered,
          total: nextTotal,
          total_pages: nextTotal === 0 ? 0 : Math.ceil(nextTotal / pageSize.value),
        };
      }
      if (selectedEntity.value?.module === "vault") {
        selectedEntity.value = null;
      }
    },
  );

  function resolvedModuleFilter(): SearchModule | null {
    if (moduleFilter.value === "all") return null;
    if (moduleFilter.value === "vault" && !ui.vaultVisible) return null;
    return moduleFilter.value;
  }

  async function runQuickSearch() {
    const trimmed = query.value.trim();
    if (!trimmed) {
      quickResults.value = [];
      isQuickOpen.value = false;
      return;
    }
    if (!isTauriRuntime()) {
      quickResults.value = [];
      isQuickOpen.value = true;
      return;
    }

    const seq = ++quickSeq;
    loadingQuick.value = true;
    try {
      const hits = await searchQuickTop5({
        query: trimmed,
        module_filter: resolvedModuleFilter(),
        include_vault: ui.vaultVisible,
      });
      if (seq !== quickSeq) return;
      quickResults.value = ui.vaultVisible
        ? hits
        : hits.filter((h) => h.module !== "vault");
      isQuickOpen.value = true;
    } finally {
      if (seq === quickSeq) {
        loadingQuick.value = false;
      }
    }
  }

  async function runFullSearch(targetPage = 1) {
    const trimmed = query.value.trim();
    page.value = Math.max(1, targetPage);
    if (!trimmed || !isTauriRuntime()) {
      fullResults.value = emptyPage(pageSize.value);
      return;
    }

    const seq = ++fullSeq;
    loadingFull.value = true;
    try {
      const response = await searchPaginated({
        query: trimmed,
        module_filter: resolvedModuleFilter(),
        include_vault: ui.vaultVisible,
        page: page.value,
        page_size: pageSize.value,
      });
      if (seq !== fullSeq) return;
      fullResults.value = ui.vaultVisible
        ? response
        : {
            ...response,
            items: response.items.filter((h) => h.module !== "vault"),
          };
      page.value = response.page;
    } finally {
      if (seq === fullSeq) {
        loadingFull.value = false;
      }
    }
  }

  function setModuleFilter(scope: SearchScopeFilter) {
    if (scope === "vault" && !ui.vaultVisible) {
      moduleFilter.value = "all";
      return;
    }
    moduleFilter.value = scope;
  }

  function setPageSize(nextSize: number) {
    pageSize.value = nextSize;
    void runFullSearch(1);
  }

  function selectHit(hit: SearchHit) {
    if (hit.module === "vault" && !ui.vaultVisible) return;
    selectedEntity.value = { module: hit.module, entityId: hit.entity_id };
    isQuickOpen.value = false;
    ui.setActiveSection(hit.module);
  }

  function clearSearch() {
    query.value = "";
    quickResults.value = [];
    isQuickOpen.value = false;
    fullResults.value = emptyPage(pageSize.value);
    page.value = 1;
  }

  return {
    query,
    moduleFilter,
    quickResults,
    isQuickOpen,
    page,
    pageSize,
    fullResults,
    loadingQuick,
    loadingFull,
    selectedEntity,
    runQuickSearch,
    runFullSearch,
    setModuleFilter,
    setPageSize,
    selectHit,
    clearSearch,
  };
});
