import { computed, ref } from "vue";
import { defineStore } from "pinia";

import type {
  NoteDetailDto,
  NoteSortBy,
  NoteSubtopicDto,
  NoteSummaryDto,
  NoteTopicTreeDto,
  NotesTreeResponseDto,
  SaveNoteInput,
  SaveNoteSubtopicInput,
  SaveNoteTopicInput,
} from "@/types/notes";
import {
  isTauriRuntime,
  notesEmptyTrash,
  notesGetById,
  notesGetTree,
  notesHardDelete,
  notesList,
  notesListTrash,
  notesRestore,
  notesSave,
  notesSaveSubtopic,
  notesSaveTopic,
  notesSoftDelete,
  notesSoftDeleteSubtopic,
  notesSoftDeleteTopic,
  notesToggleFavorite,
} from "@/api";

export const useNotesStore = defineStore("notes", () => {
  const tree = ref<NotesTreeResponseDto>({
    topics: [],
    total_active: 0,
    uncategorized_count: 0,
    trash_count: 0,
  });
  const items = ref<NoteSummaryDto[]>([]);
  const total = ref(0);
  const page = ref(1);
  const pageSize = ref(24);
  const activeNote = ref<NoteDetailDto | null>(null);
  const isEditorOpen = ref(false);
  const editorDirty = ref(false);
  const draftPreset = ref<{ topicId: string | null; subtopicId: string | null }>({
    topicId: null,
    subtopicId: null,
  });
  const trashItems = ref<NoteSummaryDto[]>([]);
  const loading = ref(false);
  const highlightedId = ref<string | null>(null);

  // Filters
  const selectedTopicId = ref<string | null>(null);
  const selectedSubtopicId = ref<string | null>(null);
  const directOnly = ref(false);
  const uncategorizedOnly = ref(false);
  const selectedTagId = ref<string | null>(null);
  const favoritesOnly = ref(false);
  const search = ref("");
  const sortBy = ref<NoteSortBy>("recent");

  let loadSeq = 0;
  let highlightTimer: ReturnType<typeof setTimeout> | null = null;

  const hasActiveFilters = computed(
    () =>
      Boolean(selectedTagId.value) ||
      favoritesOnly.value ||
      directOnly.value ||
      search.value.trim().length > 0,
  );

  async function loadTree() {
    if (!isTauriRuntime()) return;
    tree.value = await notesGetTree();
    if (
      selectedTopicId.value &&
      !tree.value.topics.some((t) => t.id === selectedTopicId.value)
    ) {
      selectedTopicId.value = null;
      selectedSubtopicId.value = null;
      directOnly.value = false;
    }
    if (selectedSubtopicId.value) {
      const exists = tree.value.topics.some((t) =>
        t.subtopics.some((s) => s.id === selectedSubtopicId.value),
      );
      if (!exists) selectedSubtopicId.value = null;
    }
  }

  async function loadTrash() {
    if (!isTauriRuntime()) return;
    trashItems.value = await notesListTrash();
  }

  async function loadNotes(targetPage?: number) {
    if (typeof targetPage === "number") {
      page.value = Math.max(1, targetPage);
    }
    if (!isTauriRuntime()) return;

    const seq = ++loadSeq;
    loading.value = true;
    try {
      const res = await notesList({
        topic_id: uncategorizedOnly.value ? null : selectedTopicId.value,
        subtopic_id: uncategorizedOnly.value ? null : selectedSubtopicId.value,
        direct_only: !uncategorizedOnly.value && !selectedSubtopicId.value && directOnly.value,
        uncategorized_only: uncategorizedOnly.value,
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

  async function initNotes() {
    await Promise.all([loadTree(), loadTrash(), loadNotes()]);
  }

  function selectAll() {
    selectedTopicId.value = null;
    selectedSubtopicId.value = null;
    directOnly.value = false;
    uncategorizedOnly.value = false;
    void loadNotes(1);
  }

  function selectUncategorized() {
    selectedTopicId.value = null;
    selectedSubtopicId.value = null;
    directOnly.value = false;
    uncategorizedOnly.value = true;
    void loadNotes(1);
  }

  function selectTopic(topicId: string, onlyDirect = false) {
    selectedTopicId.value = topicId;
    selectedSubtopicId.value = null;
    directOnly.value = onlyDirect;
    uncategorizedOnly.value = false;
    void loadNotes(1);
  }

  function selectSubtopic(topicId: string, subtopicId: string) {
    selectedTopicId.value = topicId;
    selectedSubtopicId.value = subtopicId;
    directOnly.value = false;
    uncategorizedOnly.value = false;
    void loadNotes(1);
  }

  function setPageSize(nextSize: number) {
    pageSize.value = nextSize;
    void loadNotes(1);
  }

  function resetFilters() {
    selectedTagId.value = null;
    favoritesOnly.value = false;
    directOnly.value = false;
    search.value = "";
    sortBy.value = "recent";
    void loadNotes(1);
  }

  async function openNote(id: string) {
    if (!isTauriRuntime()) return;
    const detail = await notesGetById(id);
    if (!detail) return;
    activeNote.value = detail;
    editorDirty.value = false;
    isEditorOpen.value = true;
  }

  function startNewNote() {
    activeNote.value = null;
    editorDirty.value = false;
    draftPreset.value = {
      topicId: uncategorizedOnly.value ? null : selectedTopicId.value,
      subtopicId: uncategorizedOnly.value ? null : selectedSubtopicId.value,
    };
    isEditorOpen.value = true;
  }

  function closeEditor() {
    isEditorOpen.value = false;
    editorDirty.value = false;
    activeNote.value = null;
  }

  async function saveTopic(input: SaveNoteTopicInput): Promise<NoteTopicTreeDto> {
    const saved = await notesSaveTopic(input);
    await Promise.all([loadTree(), loadNotes()]);
    return saved;
  }

  async function softDeleteTopic(topicId: string): Promise<number> {
    const count = await notesSoftDeleteTopic(topicId);
    if (selectedTopicId.value === topicId) {
      selectedTopicId.value = null;
      selectedSubtopicId.value = null;
      directOnly.value = false;
    }
    if (activeNote.value?.topic_id === topicId) {
      closeEditor();
    }
    await Promise.all([loadTree(), loadTrash(), loadNotes(1)]);
    return count;
  }

  async function saveSubtopic(input: SaveNoteSubtopicInput): Promise<NoteSubtopicDto> {
    const saved = await notesSaveSubtopic(input);
    await Promise.all([loadTree(), loadNotes()]);
    return saved;
  }

  async function softDeleteSubtopic(subtopicId: string): Promise<number> {
    const count = await notesSoftDeleteSubtopic(subtopicId);
    if (selectedSubtopicId.value === subtopicId) {
      selectedSubtopicId.value = null;
    }
    if (activeNote.value?.subtopic_id === subtopicId) {
      closeEditor();
    }
    await Promise.all([loadTree(), loadTrash(), loadNotes(1)]);
    return count;
  }

  async function saveNote(input: SaveNoteInput): Promise<NoteDetailDto> {
    const saved = await notesSave(input);
    activeNote.value = saved;
    await Promise.all([loadTree(), loadNotes()]);
    return saved;
  }

  async function toggleFavorite(id: string): Promise<NoteDetailDto | null> {
    const updated = await notesToggleFavorite(id);
    if (updated) {
      if (activeNote.value?.id === id) {
        activeNote.value = updated;
      }
      const idx = items.value.findIndex((n) => n.id === id);
      if (idx !== -1) {
        items.value[idx] = { ...items.value[idx], is_favorite: updated.is_favorite };
      }
      if (favoritesOnly.value && !updated.is_favorite) {
        await loadNotes();
      }
    }
    return updated;
  }

  async function softDeleteNote(id: string): Promise<boolean> {
    const removed = await notesSoftDelete(id);
    if (removed) {
      if (activeNote.value?.id === id) {
        closeEditor();
      }
      await Promise.all([loadTree(), loadTrash(), loadNotes()]);
    }
    return removed;
  }

  async function restoreNote(id: string): Promise<NoteDetailDto | null> {
    const restored = await notesRestore(id);
    if (restored) {
      await Promise.all([loadTree(), loadTrash(), loadNotes()]);
    }
    return restored;
  }

  async function hardDeleteNote(id: string): Promise<boolean> {
    const removed = await notesHardDelete(id);
    if (removed) {
      await Promise.all([loadTree(), loadTrash()]);
    }
    return removed;
  }

  async function emptyTrash(): Promise<number> {
    const count = await notesEmptyTrash();
    await Promise.all([loadTree(), loadTrash()]);
    return count;
  }

  function triggerHighlight(id: string) {
    highlightedId.value = id;
    if (highlightTimer) clearTimeout(highlightTimer);
    highlightTimer = setTimeout(() => {
      if (highlightedId.value === id) highlightedId.value = null;
    }, 2500);
  }

  async function focusNoteById(id: string) {
    if (!isTauriRuntime() || !id) return;
    const detail = await notesGetById(id);
    if (!detail) return;

    selectedTagId.value = null;
    favoritesOnly.value = false;
    directOnly.value = false;
    search.value = "";
    sortBy.value = "recent";

    if (detail.topic_id) {
      selectedTopicId.value = detail.topic_id;
      selectedSubtopicId.value = detail.is_direct_in_topic ? null : detail.subtopic_id;
      uncategorizedOnly.value = false;
    } else {
      selectedTopicId.value = null;
      selectedSubtopicId.value = null;
      uncategorizedOnly.value = true;
    }

    await Promise.all([loadTree(), loadTrash(), loadNotes(1)]);
    activeNote.value = detail;
    editorDirty.value = false;
    isEditorOpen.value = true;
    triggerHighlight(id);
  }

  return {
    tree,
    items,
    total,
    page,
    pageSize,
    activeNote,
    isEditorOpen,
    editorDirty,
    draftPreset,
    trashItems,
    loading,
    highlightedId,
    selectedTopicId,
    selectedSubtopicId,
    directOnly,
    uncategorizedOnly,
    selectedTagId,
    favoritesOnly,
    search,
    sortBy,
    hasActiveFilters,
    initNotes,
    loadTree,
    loadTrash,
    loadNotes,
    selectAll,
    selectUncategorized,
    selectTopic,
    selectSubtopic,
    setPageSize,
    resetFilters,
    openNote,
    startNewNote,
    closeEditor,
    saveTopic,
    softDeleteTopic,
    saveSubtopic,
    softDeleteSubtopic,
    saveNote,
    toggleFavorite,
    softDeleteNote,
    restoreNote,
    hardDeleteNote,
    emptyTrash,
    focusNoteById,
  };
});
