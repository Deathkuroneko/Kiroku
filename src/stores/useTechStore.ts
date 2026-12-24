import { computed, ref } from "vue";
import { defineStore } from "pinia";
import { useStorage } from "@vueuse/core";

import type {
  TechCategoryInput,
  TechGalleryItem,
  TechLinkedSubtitleRef,
  TechSnippetDto,
  TechSnippetInput,
  TechSortBy,
  TechSubtitleInput,
  TechTitleNode,
} from "@/types/tech";
import {
  isTauriRuntime,
  techDeleteCategory,
  techDeleteSubtitle,
  techDeleteTitle,
  techEmptyTrash,
  techGetSnippet,
  techGetSubtitleAssociations,
  techGetTree,
  techHardDeleteSnippet,
  techListGallery,
  techListPrimarySubtitles,
  techListSnippets,
  techListTrash,
  techReorderCategories,
  techReorderSubtitles,
  techReorderTitles,
  techRestoreSnippet,
  techSaveCategory,
  techSaveSnippet,
  techSaveSubtitle,
  techSaveTitle,
  techSoftDeleteSnippet,
  techToggleBlockCollapsed,
  techToggleFavorite,
} from "@/api";

export const useTechStore = defineStore("tech", () => {
  const tree = ref<TechTitleNode[]>([]);
  const selectedTitleId = ref<string | null>(null);
  const selectedCategoryId = ref<string | null>(null);
  const selectedSubtitleId = ref<string | null>(null);

  const snippets = ref<TechSnippetDto[]>([]);
  const total = ref(0);
  const page = ref(1);
  const pageSize = ref(20);
  const loading = ref(false);

  const search = ref("");
  const onlyFavorites = ref(false);
  const sortBy = ref<TechSortBy>("updated_desc");

  const associations = ref<TechLinkedSubtitleRef[]>([]);
  const primarySubtitles = ref<TechLinkedSubtitleRef[]>([]);
  const galleryItems = ref<TechGalleryItem[]>([]);
  const trashItems = ref<TechSnippetDto[]>([]);
  const highlightedId = ref<string | null>(null);
  const expandedSnippetIds = ref<Set<string>>(new Set());

  const expandedTitleIds = useStorage<string[]>("kiroku:tech-expanded-titles", []);
  const expandedCategoryIds = useStorage<string[]>("kiroku:tech-expanded-categories", []);
  const treeCollapsed = useStorage<boolean>("kiroku:tech-tree-collapsed", false);

  const totalAllSnippets = computed(() =>
    tree.value.reduce((acc, t) => acc + t.snippet_count, 0),
  );

  const allVisibleExpanded = computed(
    () =>
      snippets.value.length > 0 &&
      snippets.value.every((s) => expandedSnippetIds.value.has(s.id)),
  );

  const activeScopeBreadcrumb = computed(() => {
    if (selectedSubtitleId.value) {
      for (const t of tree.value) {
        for (const c of t.categories) {
          const sub = c.subtitles.find((s) => s.id === selectedSubtitleId.value);
          if (sub) return `${t.name} › ${c.name} › ${sub.name}`;
        }
      }
    }
    if (selectedCategoryId.value) {
      for (const t of tree.value) {
        const c = t.categories.find((cat) => cat.id === selectedCategoryId.value);
        if (c) return `${t.name} › ${c.name}`;
      }
    }
    if (selectedTitleId.value) {
      const t = tree.value.find((x) => x.id === selectedTitleId.value);
      if (t) return t.name;
    }
    return "Todo Tech";
  });

  const activeSubtitleIsPrimary = computed(() => {
    if (!selectedSubtitleId.value) return true;
    for (const t of tree.value) {
      for (const c of t.categories) {
        const sub = c.subtitles.find((s) => s.id === selectedSubtitleId.value);
        if (sub) return sub.is_primary;
      }
    }
    return true;
  });

  let loadSeq = 0;

  async function fetchTree() {
    if (!isTauriRuntime()) return;
    tree.value = await techGetTree();
  }

  async function fetchAssociations() {
    if (!isTauriRuntime() || !selectedSubtitleId.value) {
      associations.value = [];
      return;
    }
    associations.value = await techGetSubtitleAssociations(selectedSubtitleId.value);
  }

  async function fetchSnippets(targetPage = page.value) {
    if (!isTauriRuntime()) return;
    page.value = Math.max(1, targetPage);
    const seq = ++loadSeq;
    loading.value = true;
    try {
      const res = await techListSnippets({
        title_id: selectedCategoryId.value || selectedSubtitleId.value ? null : selectedTitleId.value,
        category_id: selectedSubtitleId.value ? null : selectedCategoryId.value,
        subtitle_id: selectedSubtitleId.value,
        search: search.value.trim() || null,
        only_favorites: onlyFavorites.value,
        sort_by: sortBy.value,
        page: page.value,
        page_size: pageSize.value,
      });
      if (seq !== loadSeq) return;
      snippets.value = res.items;
      total.value = res.total;
      page.value = res.page;
    } finally {
      if (seq === loadSeq) loading.value = false;
    }
  }

  async function fetchPrimarySubtitles() {
    if (!isTauriRuntime()) return;
    primarySubtitles.value = await techListPrimarySubtitles();
  }

  async function fetchGallery() {
    if (!isTauriRuntime()) return;
    galleryItems.value = await techListGallery();
  }

  async function fetchTrash() {
    if (!isTauriRuntime()) return;
    trashItems.value = await techListTrash();
  }

  async function initTech() {
    await Promise.all([fetchTree(), fetchSnippets(1), fetchTrash(), fetchPrimarySubtitles()]);
  }

  function ensureExpanded(titleId: string, categoryId?: string) {
    if (!expandedTitleIds.value.includes(titleId)) {
      expandedTitleIds.value = [...expandedTitleIds.value, titleId];
    }
    if (categoryId && !expandedCategoryIds.value.includes(categoryId)) {
      expandedCategoryIds.value = [...expandedCategoryIds.value, categoryId];
    }
  }

  function selectAll() {
    selectedTitleId.value = null;
    selectedCategoryId.value = null;
    selectedSubtitleId.value = null;
    associations.value = [];
    void fetchSnippets(1);
  }

  function selectTitle(titleId: string) {
    selectedTitleId.value = titleId;
    selectedCategoryId.value = null;
    selectedSubtitleId.value = null;
    associations.value = [];
    ensureExpanded(titleId);
    void fetchSnippets(1);
  }

  function selectCategory(titleId: string, categoryId: string) {
    selectedTitleId.value = titleId;
    selectedCategoryId.value = categoryId;
    selectedSubtitleId.value = null;
    associations.value = [];
    ensureExpanded(titleId, categoryId);
    void fetchSnippets(1);
  }

  function selectSubtitle(titleId: string, categoryId: string, subtitleId: string) {
    selectedTitleId.value = titleId;
    selectedCategoryId.value = categoryId;
    selectedSubtitleId.value = subtitleId;
    ensureExpanded(titleId, categoryId);
    void Promise.all([fetchSnippets(1), fetchAssociations()]);
  }

  async function navigateToSubtitle(subtitleId: string) {
    for (const t of tree.value) {
      for (const c of t.categories) {
        if (c.subtitles.some((s) => s.id === subtitleId)) {
          selectedTitleId.value = t.id;
          selectedCategoryId.value = c.id;
          selectedSubtitleId.value = subtitleId;
          ensureExpanded(t.id, c.id);
          await Promise.all([fetchSnippets(1), fetchAssociations()]);
          return;
        }
      }
    }
  }

  async function focusSnippetById(id: string) {
    if (!isTauriRuntime()) return;
    const snip = await techGetSnippet(id);
    if (!snip || snip.deleted_at) return;

    selectedTitleId.value = snip.title_id;
    selectedCategoryId.value = snip.category_is_default ? null : snip.category_id;
    selectedSubtitleId.value =
      snip.category_is_default || snip.subtitle_is_default ? null : snip.subtitle_id;
    ensureExpanded(snip.title_id, snip.category_is_default ? undefined : snip.category_id);
    const nextExpanded = new Set(expandedSnippetIds.value);
    nextExpanded.add(snip.id);
    expandedSnippetIds.value = nextExpanded;
    await Promise.all([fetchSnippets(1), fetchAssociations()]);

    highlightedId.value = snip.id;
    setTimeout(() => {
      if (highlightedId.value === snip.id) highlightedId.value = null;
    }, 2600);
  }

  function toggleSnippetExpanded(id: string) {
    const next = new Set(expandedSnippetIds.value);
    if (next.has(id)) next.delete(id);
    else next.add(id);
    expandedSnippetIds.value = next;
  }

  function expandAllVisible() {
    const next = new Set(expandedSnippetIds.value);
    for (const s of snippets.value) next.add(s.id);
    expandedSnippetIds.value = next;
  }

  function collapseAllVisible() {
    const next = new Set(expandedSnippetIds.value);
    for (const s of snippets.value) next.delete(s.id);
    expandedSnippetIds.value = next;
  }

  function toggleTitleExpanded(id: string) {
    expandedTitleIds.value = expandedTitleIds.value.includes(id)
      ? expandedTitleIds.value.filter((x) => x !== id)
      : [...expandedTitleIds.value, id];
  }

  function toggleCategoryExpanded(id: string) {
    expandedCategoryIds.value = expandedCategoryIds.value.includes(id)
      ? expandedCategoryIds.value.filter((x) => x !== id)
      : [...expandedCategoryIds.value, id];
  }

  async function saveTitle(name: string, id?: string | null) {
    const saved = await techSaveTitle({ name }, id);
    await fetchTree();
    if (!id) ensureExpanded(saved.id);
  }

  async function deleteTitle(id: string) {
    await techDeleteTitle(id);
    if (selectedTitleId.value === id) selectAll();
    await Promise.all([fetchTree(), fetchSnippets(1), fetchTrash(), fetchPrimarySubtitles()]);
  }

  async function reorderTitles(orderedIds: string[]) {
    await techReorderTitles(orderedIds);
    await fetchTree();
  }

  async function saveCategory(input: TechCategoryInput, id?: string | null) {
    const saved = await techSaveCategory(input, id);
    await fetchTree();
    if (!id) ensureExpanded(input.title_id, saved.id);
  }

  async function deleteCategory(id: string) {
    await techDeleteCategory(id);
    if (selectedCategoryId.value === id) {
      selectedCategoryId.value = null;
      selectedSubtitleId.value = null;
    }
    await Promise.all([fetchTree(), fetchSnippets(1), fetchTrash(), fetchPrimarySubtitles()]);
  }

  async function reorderCategories(titleId: string, orderedIds: string[]) {
    await techReorderCategories(titleId, orderedIds);
    await fetchTree();
  }

  async function saveSubtitle(input: TechSubtitleInput, id?: string | null) {
    await techSaveSubtitle(input, id);
    await Promise.all([fetchTree(), fetchPrimarySubtitles(), fetchAssociations()]);
  }

  async function deleteSubtitle(id: string) {
    await techDeleteSubtitle(id);
    if (selectedSubtitleId.value === id) {
      selectedSubtitleId.value = null;
      associations.value = [];
    }
    await Promise.all([fetchTree(), fetchSnippets(1), fetchTrash(), fetchPrimarySubtitles()]);
  }

  async function reorderSubtitles(categoryId: string, orderedIds: string[]) {
    await techReorderSubtitles(categoryId, orderedIds);
    await fetchTree();
  }

  async function saveSnippet(
    input: TechSnippetInput,
    id?: string | null,
  ): Promise<TechSnippetDto> {
    const saved = await techSaveSnippet(input, id);
    await Promise.all([fetchTree(), fetchSnippets(id ? page.value : 1)]);
    return saved;
  }

  async function toggleFavorite(snippetId: string) {
    const next = await techToggleFavorite(snippetId);
    const target = snippets.value.find((s) => s.id === snippetId);
    if (target) target.is_favorite = next;
    if (onlyFavorites.value && !next) {
      await fetchSnippets(page.value);
    }
  }

  async function toggleBlockCollapsed(snippetId: string, blockId: string) {
    const next = await techToggleBlockCollapsed(blockId);
    const snip = snippets.value.find((s) => s.id === snippetId);
    const blk = snip?.blocks.find((b) => b.id === blockId);
    if (blk) blk.is_collapsed = next;
  }

  async function moveToTrash(id: string) {
    await techSoftDeleteSnippet(id);
    await Promise.all([fetchTree(), fetchSnippets(page.value), fetchTrash()]);
  }

  async function restoreSnippet(id: string) {
    await techRestoreSnippet(id);
    await Promise.all([fetchTree(), fetchSnippets(page.value), fetchTrash(), fetchPrimarySubtitles()]);
  }

  async function permanentlyDelete(id: string) {
    await techHardDeleteSnippet(id);
    await fetchTrash();
  }

  async function emptyTrash(): Promise<number> {
    const removed = await techEmptyTrash();
    await Promise.all([fetchTree(), fetchSnippets(page.value), fetchTrash(), fetchPrimarySubtitles()]);
    return removed;
  }

  function setPageSize(nextSize: number) {
    pageSize.value = nextSize;
    void fetchSnippets(1);
  }

  return {
    tree,
    selectedTitleId,
    selectedCategoryId,
    selectedSubtitleId,
    snippets,
    total,
    page,
    pageSize,
    loading,
    search,
    onlyFavorites,
    sortBy,
    associations,
    primarySubtitles,
    galleryItems,
    trashItems,
    highlightedId,
    expandedSnippetIds,
    expandedTitleIds,
    expandedCategoryIds,
    treeCollapsed,
    totalAllSnippets,
    allVisibleExpanded,
    activeScopeBreadcrumb,
    activeSubtitleIsPrimary,
    fetchTree,
    fetchSnippets,
    fetchAssociations,
    fetchPrimarySubtitles,
    fetchGallery,
    fetchTrash,
    initTech,
    selectAll,
    selectTitle,
    selectCategory,
    selectSubtitle,
    navigateToSubtitle,
    focusSnippetById,
    toggleSnippetExpanded,
    expandAllVisible,
    collapseAllVisible,
    toggleTitleExpanded,
    toggleCategoryExpanded,
    saveTitle,
    deleteTitle,
    reorderTitles,
    saveCategory,
    deleteCategory,
    reorderCategories,
    saveSubtitle,
    deleteSubtitle,
    reorderSubtitles,
    saveSnippet,
    toggleFavorite,
    toggleBlockCollapsed,
    moveToTrash,
    restoreSnippet,
    permanentlyDelete,
    emptyTrash,
    setPageSize,
  };
});
