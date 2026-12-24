import { computed, ref } from "vue";
import { defineStore } from "pinia";
import { useStorage } from "@vueuse/core";

import type {
  MediaItemDto,
  MediaItemInput,
  MediaSortBy,
  MediaStatus,
  MediaSubtype,
  MediaTitleNode,
} from "@/types/media";
import {
  isTauriRuntime,
  mediaDeleteCollection,
  mediaDeleteTitle,
  mediaEmptyTrash,
  mediaGetItem,
  mediaGetTree,
  mediaHardDeleteItem,
  mediaListItems,
  mediaListTrash,
  mediaReorderCollections,
  mediaReorderTitles,
  mediaRestoreItem,
  mediaSaveCollection,
  mediaSaveItem,
  mediaSaveTitle,
  mediaSoftDeleteItem,
} from "@/api";

export const useMediaStore = defineStore("media", () => {
  const tree = ref<MediaTitleNode[]>([]);
  const selectedTitleId = ref<string | null>(null);
  const selectedCollectionId = ref<string | null>(null);

  const items = ref<MediaItemDto[]>([]);
  const total = ref(0);
  const page = ref(1);
  const pageSize = ref(20);
  const loading = ref(false);

  const search = ref("");
  const subtypeFilter = ref<MediaSubtype | null>(null);
  const statusFilter = ref<MediaStatus | null>(null);
  const tagIdsFilter = ref<string[]>([]);
  const sortBy = ref<MediaSortBy>("updated_desc");

  const viewMode = useStorage<"grid" | "list">("kiroku:media-view-mode", "grid");
  const expandedTitleIds = useStorage<string[]>("kiroku:media-expanded-titles", []);
  const treeCollapsed = useStorage<boolean>("kiroku:media-tree-collapsed", false);

  const trashItems = ref<MediaItemDto[]>([]);
  const highlightedId = ref<string | null>(null);

  const totalAllItems = computed(() =>
    tree.value.reduce((acc, t) => acc + t.item_count, 0),
  );

  const hasActiveFilters = computed(
    () =>
      search.value.trim().length > 0 ||
      subtypeFilter.value !== null ||
      statusFilter.value !== null ||
      tagIdsFilter.value.length > 0,
  );

  const activeScopeLabel = computed(() => {
    if (selectedCollectionId.value) {
      for (const title of tree.value) {
        const col = title.collections.find((c) => c.id === selectedCollectionId.value);
        if (col) return `${title.name} › ${col.name}`;
      }
    }
    if (selectedTitleId.value) {
      const title = tree.value.find((t) => t.id === selectedTitleId.value);
      if (title) return title.name;
    }
    return "Todo Media";
  });

  let loadSeq = 0;

  async function fetchTree() {
    if (!isTauriRuntime()) return;
    tree.value = await mediaGetTree();
  }

  async function fetchItems(targetPage = page.value) {
    if (!isTauriRuntime()) return;
    page.value = Math.max(1, targetPage);
    const seq = ++loadSeq;
    loading.value = true;
    try {
      const res = await mediaListItems({
        title_id: selectedCollectionId.value ? null : selectedTitleId.value,
        collection_id: selectedCollectionId.value,
        search: search.value.trim() || null,
        subtype: subtypeFilter.value,
        status: statusFilter.value,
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
      if (seq === loadSeq) loading.value = false;
    }
  }

  async function fetchTrash() {
    if (!isTauriRuntime()) return;
    trashItems.value = await mediaListTrash();
  }

  async function initMedia() {
    await Promise.all([fetchTree(), fetchItems(1), fetchTrash()]);
  }

  function selectAll() {
    selectedTitleId.value = null;
    selectedCollectionId.value = null;
    void fetchItems(1);
  }

  function selectTitle(titleId: string) {
    selectedTitleId.value = titleId;
    selectedCollectionId.value = null;
    if (!expandedTitleIds.value.includes(titleId)) {
      expandedTitleIds.value = [...expandedTitleIds.value, titleId];
    }
    void fetchItems(1);
  }

  function selectCollection(titleId: string, collectionId: string) {
    selectedTitleId.value = titleId;
    selectedCollectionId.value = collectionId;
    if (!expandedTitleIds.value.includes(titleId)) {
      expandedTitleIds.value = [...expandedTitleIds.value, titleId];
    }
    void fetchItems(1);
  }

  function toggleTitleExpanded(titleId: string) {
    if (expandedTitleIds.value.includes(titleId)) {
      expandedTitleIds.value = expandedTitleIds.value.filter((id) => id !== titleId);
    } else {
      expandedTitleIds.value = [...expandedTitleIds.value, titleId];
    }
  }

  async function saveTitle(name: string, id?: string | null) {
    const saved = await mediaSaveTitle({ name }, id);
    await fetchTree();
    if (!id && !expandedTitleIds.value.includes(saved.id)) {
      expandedTitleIds.value = [...expandedTitleIds.value, saved.id];
    }
    return saved;
  }

  async function deleteTitle(id: string) {
    await mediaDeleteTitle(id);
    if (selectedTitleId.value === id) {
      selectedTitleId.value = null;
      selectedCollectionId.value = null;
    }
    await Promise.all([fetchTree(), fetchItems(1), fetchTrash()]);
  }

  async function reorderTitles(orderedIds: string[]) {
    await mediaReorderTitles(orderedIds);
    await fetchTree();
  }

  async function saveCollection(titleId: string, name: string, id?: string | null) {
    const saved = await mediaSaveCollection({ title_id: titleId, name }, id);
    await fetchTree();
    if (!expandedTitleIds.value.includes(titleId)) {
      expandedTitleIds.value = [...expandedTitleIds.value, titleId];
    }
    return saved;
  }

  async function deleteCollection(id: string) {
    await mediaDeleteCollection(id);
    if (selectedCollectionId.value === id) {
      selectedCollectionId.value = null;
    }
    await Promise.all([fetchTree(), fetchItems(1), fetchTrash()]);
  }

  async function reorderCollections(titleId: string, orderedIds: string[]) {
    await mediaReorderCollections(titleId, orderedIds);
    await fetchTree();
  }

  async function saveItem(input: MediaItemInput, id?: string | null): Promise<MediaItemDto> {
    const saved = await mediaSaveItem(input, id);
    await Promise.all([fetchTree(), fetchItems(id ? page.value : 1)]);
    return saved;
  }

  async function moveToTrash(id: string) {
    await mediaSoftDeleteItem(id);
    await Promise.all([fetchTree(), fetchItems(page.value), fetchTrash()]);
  }

  async function restoreItem(id: string, targetCollectionId?: string | null) {
    await mediaRestoreItem(id, targetCollectionId);
    await Promise.all([fetchTree(), fetchItems(page.value), fetchTrash()]);
  }

  async function permanentlyDelete(id: string) {
    await mediaHardDeleteItem(id);
    await fetchTrash();
  }

  async function emptyTrash(): Promise<number> {
    const removed = await mediaEmptyTrash();
    await Promise.all([fetchTree(), fetchItems(page.value), fetchTrash()]);
    return removed;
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
    subtypeFilter.value = null;
    statusFilter.value = null;
    tagIdsFilter.value = [];
    void fetchItems(1);
  }

  function setPageSize(nextSize: number) {
    pageSize.value = nextSize;
    void fetchItems(1);
  }

  async function focusItemById(id: string): Promise<MediaItemDto | null> {
    if (!isTauriRuntime()) return null;
    const item = await mediaGetItem(id);
    if (!item || item.deleted_at) return null;

    selectedTitleId.value = item.title_id;
    selectedCollectionId.value = item.collection_is_default ? null : item.collection_id;
    if (!expandedTitleIds.value.includes(item.title_id)) {
      expandedTitleIds.value = [...expandedTitleIds.value, item.title_id];
    }
    await fetchItems(1);
    highlightedId.value = item.id;
    setTimeout(() => {
      if (highlightedId.value === item.id) highlightedId.value = null;
    }, 2400);
    return item;
  }

  return {
    tree,
    selectedTitleId,
    selectedCollectionId,
    items,
    total,
    page,
    pageSize,
    loading,
    search,
    subtypeFilter,
    statusFilter,
    tagIdsFilter,
    sortBy,
    viewMode,
    expandedTitleIds,
    treeCollapsed,
    trashItems,
    highlightedId,
    totalAllItems,
    hasActiveFilters,
    activeScopeLabel,
    fetchTree,
    fetchItems,
    fetchTrash,
    initMedia,
    selectAll,
    selectTitle,
    selectCollection,
    toggleTitleExpanded,
    saveTitle,
    deleteTitle,
    reorderTitles,
    saveCollection,
    deleteCollection,
    reorderCollections,
    saveItem,
    moveToTrash,
    restoreItem,
    permanentlyDelete,
    emptyTrash,
    toggleTagFilter,
    resetFilters,
    setPageSize,
    focusItemById,
  };
});
