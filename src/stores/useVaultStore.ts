import { computed, ref } from "vue";
import { defineStore } from "pinia";
import { useStorage } from "@vueuse/core";
import type {
  VaultBrokenFileReport,
  VaultExecutionType,
  VaultItemDto,
  VaultItemInput,
  VaultSortBy,
  VaultStatus,
  VaultStorageStatus,
} from "@/types/vault";
import {
  isTauriRuntime,
  vaultEmptyTrash,
  vaultGet,
  vaultHardDelete,
  vaultList,
  vaultListExtensions,
  vaultListTrash,
  vaultRestore,
  vaultSave,
  vaultSoftDelete,
  vaultVerifyLocalFiles,
} from "@/api";

export const useVaultStore = defineStore("vault", () => {
  const items = ref<VaultItemDto[]>([]);
  const total = ref(0);
  const page = ref(1);
  const pageSize = ref(20);
  const loading = ref(false);

  // Filters & sorting
  const search = ref("");
  const statusFilter = ref<VaultStatus | null>(null);
  const executionFilter = ref<VaultExecutionType | null>(null);
  const storageFilter = ref<VaultStorageStatus | null>(null);
  const storageRootFilter = ref<string | null>(null);
  const fileExtFilter = ref<string | null>(null);
  const tagIdsFilter = ref<string[]>([]);
  const sortBy = ref<VaultSortBy>("updated_desc");

  // UI & auxiliary state
  const viewMode = useStorage<"list" | "gallery">("kiroku:vault-view-mode", "list");
  const expandedIds = ref<Set<string>>(new Set());
  const highlightedId = ref<string | null>(null);
  const missingFileIds = ref<Set<string>>(new Set());
  const extensions = ref<string[]>([]);
  const trashItems = ref<VaultItemDto[]>([]);
  const loadingTrash = ref(false);
  const verifyingFiles = ref(false);

  const hasActiveFilters = computed(
    () =>
      search.value.trim().length > 0 ||
      statusFilter.value !== null ||
      executionFilter.value !== null ||
      storageFilter.value !== null ||
      storageRootFilter.value !== null ||
      fileExtFilter.value !== null ||
      tagIdsFilter.value.length > 0,
  );

  let loadSeq = 0;

  async function fetchItems(targetPage = page.value) {
    if (!isTauriRuntime()) return;
    page.value = Math.max(1, targetPage);
    const seq = ++loadSeq;
    loading.value = true;
    try {
      const res = await vaultList({
        search: search.value.trim() || null,
        status: statusFilter.value,
        execution_type: executionFilter.value,
        storage_status: storageFilter.value,
        storage_root_id: storageRootFilter.value,
        file_ext: fileExtFilter.value,
        tag_ids: tagIdsFilter.value,
        sort_by: sortBy.value,
        page: page.value,
        page_size: pageSize.value,
      });
      if (seq !== loadSeq) return;
      items.value = res.items;
      total.value = res.total;
      page.value = res.page;
    } finally {
      if (seq === loadSeq) {
        loading.value = false;
      }
    }
  }

  async function fetchExtensions() {
    if (!isTauriRuntime()) return;
    extensions.value = await vaultListExtensions();
  }

  async function fetchTrash() {
    if (!isTauriRuntime()) return;
    loadingTrash.value = true;
    try {
      trashItems.value = await vaultListTrash();
    } finally {
      loadingTrash.value = false;
    }
  }

  async function initVault() {
    await Promise.all([fetchItems(1), fetchExtensions(), fetchTrash()]);
  }

  async function saveItem(input: VaultItemInput, id?: string | null): Promise<VaultItemDto> {
    const saved = await vaultSave(input, id);
    await Promise.all([fetchItems(id ? page.value : 1), fetchExtensions()]);
    expandedIds.value.add(saved.id);
    return saved;
  }

  async function moveToTrash(id: string) {
    await vaultSoftDelete(id);
    expandedIds.value.delete(id);
    missingFileIds.value.delete(id);
    await Promise.all([fetchItems(page.value), fetchTrash(), fetchExtensions()]);
  }

  async function restoreItem(id: string) {
    await vaultRestore(id);
    await Promise.all([fetchItems(page.value), fetchTrash(), fetchExtensions()]);
  }

  async function permanentlyDelete(id: string) {
    await vaultHardDelete(id);
    await fetchTrash();
  }

  async function emptyTrash(): Promise<number> {
    const removed = await vaultEmptyTrash();
    await Promise.all([fetchItems(page.value), fetchTrash(), fetchExtensions()]);
    return removed;
  }

  async function verifyLocalFiles(): Promise<VaultBrokenFileReport> {
    verifyingFiles.value = true;
    try {
      const report = await vaultVerifyLocalFiles();
      missingFileIds.value = new Set(report.missing_ids);
      return report;
    } finally {
      verifyingFiles.value = false;
    }
  }

  function toggleExpand(id: string) {
    const next = new Set(expandedIds.value);
    if (next.has(id)) {
      next.delete(id);
    } else {
      next.add(id);
    }
    expandedIds.value = next;
  }

  function toggleTagFilter(tagId: string) {
    if (tagIdsFilter.value.includes(tagId)) {
      tagIdsFilter.value = tagIdsFilter.value.filter((t) => t !== tagId);
    } else {
      tagIdsFilter.value = [...tagIdsFilter.value, tagId];
    }
    void fetchItems(1);
  }

  function resetFilters() {
    search.value = "";
    statusFilter.value = null;
    executionFilter.value = null;
    storageFilter.value = null;
    storageRootFilter.value = null;
    fileExtFilter.value = null;
    tagIdsFilter.value = [];
    void fetchItems(1);
  }

  function setPageSize(nextSize: number) {
    pageSize.value = nextSize;
    void fetchItems(1);
  }

  async function focusItemById(id: string) {
    if (!isTauriRuntime()) return;
    if (!items.value.some((i) => i.id === id)) {
      const fetched = await vaultGet(id);
      if (fetched && !fetched.deleted_at) {
        items.value = [fetched, ...items.value.filter((i) => i.id !== id)];
      }
    }
    const next = new Set(expandedIds.value);
    next.add(id);
    expandedIds.value = next;
    highlightedId.value = id;
    setTimeout(() => {
      if (highlightedId.value === id) {
        highlightedId.value = null;
      }
    }, 2400);
  }

  return {
    items,
    total,
    page,
    pageSize,
    loading,
    search,
    statusFilter,
    executionFilter,
    storageFilter,
    storageRootFilter,
    fileExtFilter,
    tagIdsFilter,
    sortBy,
    viewMode,
    expandedIds,
    highlightedId,
    missingFileIds,
    extensions,
    trashItems,
    loadingTrash,
    verifyingFiles,
    hasActiveFilters,
    fetchItems,
    fetchExtensions,
    fetchTrash,
    initVault,
    saveItem,
    moveToTrash,
    restoreItem,
    permanentlyDelete,
    emptyTrash,
    verifyLocalFiles,
    toggleExpand,
    toggleTagFilter,
    resetFilters,
    setPageSize,
    focusItemById,
  };
});
