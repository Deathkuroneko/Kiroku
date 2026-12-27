import { computed, ref } from "vue";
import { defineStore } from "pinia";

import type {
  LinkFolderDto,
  LinkItemDto,
  LinkSortBy,
  SaveLinkFolderInput,
  SaveLinkInput,
} from "@/types/links";
import {
  isTauriRuntime,
  linksDeleteFolder,
  linksEmptyTrash,
  linksGetById,
  linksHardDelete,
  linksList,
  linksListFolders,
  linksListKinds,
  linksListTrash,
  linksRestore,
  linksSave,
  linksSaveFolder,
  linksSoftDelete,
  linksToggleFavorite,
} from "@/api";

export const useLinksStore = defineStore("links", () => {
  const folders = ref<LinkFolderDto[]>([]);
  const items = ref<LinkItemDto[]>([]);
  const total = ref(0);
  const page = ref(1);
  const pageSize = ref(24);
  const kinds = ref<string[]>([
    "Herramienta",
    "Repositorio",
    "Modelos / IA",
    "Documentación",
    "Referencia",
  ]);
  const trashItems = ref<LinkItemDto[]>([]);
  const loading = ref(false);
  const highlightedId = ref<string | null>(null);

  const allCount = ref(0);
  const uncategorizedCount = ref(0);

  // Filters persisted in store state
  const selectedFolderId = ref<string | null>(null);
  const uncategorizedOnly = ref(false);
  const selectedKind = ref<string | null>(null);
  const selectedTagId = ref<string | null>(null);
  const favoritesOnly = ref(false);
  const search = ref("");
  const sortBy = ref<LinkSortBy>("recent");

  let highlightTimer: ReturnType<typeof setTimeout> | null = null;
  let loadSeq = 0;

  const hasActiveFilters = computed(
    () =>
      Boolean(selectedKind.value) ||
      Boolean(selectedTagId.value) ||
      favoritesOnly.value ||
      search.value.trim().length > 0,
  );

  async function refreshSidebarCounts() {
    if (!isTauriRuntime()) return;
    const [allRes, uncatRes] = await Promise.all([
      linksList({
        folder_id: null,
        uncategorized_only: false,
        kind: null,
        tag_id: null,
        favorites_only: false,
        search: null,
        sort_by: "recent",
        page: 1,
        page_size: 1,
      }),
      linksList({
        folder_id: null,
        uncategorized_only: true,
        kind: null,
        tag_id: null,
        favorites_only: false,
        search: null,
        sort_by: "recent",
        page: 1,
        page_size: 1,
      }),
    ]);
    allCount.value = allRes.total;
    uncategorizedCount.value = uncatRes.total;
  }

  async function loadFolders() {
    if (!isTauriRuntime()) return;
    folders.value = await linksListFolders();
    if (
      selectedFolderId.value &&
      !folders.value.some((f) => f.id === selectedFolderId.value)
    ) {
      selectedFolderId.value = null;
    }
    await refreshSidebarCounts();
  }

  async function loadKinds() {
    if (!isTauriRuntime()) return;
    kinds.value = await linksListKinds();
  }

  async function loadTrash() {
    if (!isTauriRuntime()) return;
    trashItems.value = await linksListTrash();
  }

  async function loadLinks(targetPage?: number) {
    if (typeof targetPage === "number") {
      page.value = Math.max(1, targetPage);
    }
    if (!isTauriRuntime()) return;

    const seq = ++loadSeq;
    loading.value = true;
    try {
      const res = await linksList({
        folder_id: uncategorizedOnly.value ? null : selectedFolderId.value,
        uncategorized_only: uncategorizedOnly.value,
        kind: selectedKind.value,
        tag_id: selectedTagId.value,
        favorites_only: favoritesOnly.value,
        search: search.value.trim() || null,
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

  async function initLinks() {
    await Promise.all([loadFolders(), loadKinds(), loadTrash(), loadLinks()]);
  }

  function selectAllFolder() {
    selectedFolderId.value = null;
    uncategorizedOnly.value = false;
    void loadLinks(1);
  }

  function selectUncategorized() {
    selectedFolderId.value = null;
    uncategorizedOnly.value = true;
    void loadLinks(1);
  }

  function selectFolder(folderId: string) {
    selectedFolderId.value = folderId;
    uncategorizedOnly.value = false;
    void loadLinks(1);
  }

  function setPageSize(nextSize: number) {
    pageSize.value = nextSize;
    void loadLinks(1);
  }

  function resetFilters() {
    selectedKind.value = null;
    selectedTagId.value = null;
    favoritesOnly.value = false;
    search.value = "";
    sortBy.value = "recent";
    void loadLinks(1);
  }

  async function saveFolder(input: SaveLinkFolderInput): Promise<LinkFolderDto> {
    const saved = await linksSaveFolder(input);
    await Promise.all([loadFolders(), loadLinks()]);
    return saved;
  }

  async function deleteFolder(id: string): Promise<number> {
    const affected = await linksDeleteFolder(id);
    if (selectedFolderId.value === id) {
      selectedFolderId.value = null;
    }
    await Promise.all([loadFolders(), loadLinks(1)]);
    return affected;
  }

  async function saveLink(input: SaveLinkInput): Promise<LinkItemDto> {
    const saved = await linksSave(input);
    await Promise.all([loadFolders(), loadKinds(), loadLinks()]);
    return saved;
  }

  async function toggleFavorite(id: string): Promise<LinkItemDto | null> {
    const updated = await linksToggleFavorite(id);
    if (updated) {
      const idx = items.value.findIndex((item) => item.id === id);
      if (idx !== -1) {
        items.value[idx] = updated;
      }
      if (favoritesOnly.value && !updated.is_favorite) {
        await loadLinks();
      }
    }
    return updated;
  }

  async function softDeleteLink(id: string): Promise<boolean> {
    const removed = await linksSoftDelete(id);
    if (removed) {
      await Promise.all([loadFolders(), loadKinds(), loadTrash(), loadLinks()]);
    }
    return removed;
  }

  async function restoreLink(id: string): Promise<LinkItemDto | null> {
    const restored = await linksRestore(id);
    if (restored) {
      await Promise.all([loadFolders(), loadKinds(), loadTrash(), loadLinks()]);
    }
    return restored;
  }

  async function hardDeleteLink(id: string): Promise<boolean> {
    const removed = await linksHardDelete(id);
    if (removed) {
      await loadTrash();
    }
    return removed;
  }

  async function emptyTrash(): Promise<number> {
    const count = await linksEmptyTrash();
    await loadTrash();
    return count;
  }

  function triggerHighlight(id: string) {
    highlightedId.value = id;
    if (highlightTimer) clearTimeout(highlightTimer);
    highlightTimer = setTimeout(() => {
      if (highlightedId.value === id) {
        highlightedId.value = null;
      }
    }, 2500);
  }

  async function focusItemById(id: string) {
    if (!isTauriRuntime() || !id) return;
    const item = await linksGetById(id);
    if (!item) return;

    // Clear filters that could hide the target item
    selectedKind.value = null;
    selectedTagId.value = null;
    favoritesOnly.value = false;
    search.value = "";
    sortBy.value = "recent";

    if (item.folder_id) {
      selectedFolderId.value = item.folder_id;
      uncategorizedOnly.value = false;
    } else {
      selectedFolderId.value = null;
      uncategorizedOnly.value = false;
    }

    await Promise.all([loadFolders(), loadKinds(), loadTrash()]);
    await loadLinks(1);

    // If still not on page 1 (large folder), filter by title so it's immediately visible
    if (!items.value.some((entry) => entry.id === id)) {
      search.value = item.title;
      await loadLinks(1);
    }

    triggerHighlight(id);
  }

  return {
    folders,
    items,
    total,
    page,
    pageSize,
    kinds,
    trashItems,
    loading,
    highlightedId,
    allCount,
    uncategorizedCount,
    selectedFolderId,
    uncategorizedOnly,
    selectedKind,
    selectedTagId,
    favoritesOnly,
    search,
    sortBy,
    hasActiveFilters,
    initLinks,
    loadFolders,
    loadKinds,
    loadTrash,
    loadLinks,
    selectAllFolder,
    selectUncategorized,
    selectFolder,
    setPageSize,
    resetFilters,
    saveFolder,
    deleteFolder,
    saveLink,
    toggleFavorite,
    softDeleteLink,
    restoreLink,
    hardDeleteLink,
    emptyTrash,
    focusItemById,
  };
});
