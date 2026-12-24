import { computed, ref } from "vue";
import { defineStore } from "pinia";
import type { StorageRoot, StorageRootInput, Tag, TagInput } from "@/types/core";
import {
  createStorageRoot,
  createTag,
  deleteStorageRoot as apiDeleteStorageRoot,
  deleteTag as apiDeleteTag,
  isTauriRuntime,
  listStorageRoots,
  listTags,
  updateStorageRoot,
  updateTag,
} from "@/api";

export const useCoreStore = defineStore("core", () => {
  const tags = ref<Tag[]>([]);
  const storageRoots = ref<StorageRoot[]>([]);
  const loading = ref(false);
  const loaded = ref(false);

  const tagMap = computed(() => {
    const map = new Map<string, Tag>();
    for (const tag of tags.value) {
      map.set(tag.id, tag);
    }
    return map;
  });

  const storageRootMap = computed(() => {
    const map = new Map<string, StorageRoot>();
    for (const root of storageRoots.value) {
      map.set(root.id, root);
    }
    return map;
  });

  async function loadCoreData() {
    if (!isTauriRuntime()) {
      loaded.value = true;
      return;
    }

    loading.value = true;
    try {
      const [fetchedTags, fetchedRoots] = await Promise.all([
        listTags(),
        listStorageRoots(),
      ]);
      tags.value = fetchedTags;
      storageRoots.value = fetchedRoots;
      loaded.value = true;
    } finally {
      loading.value = false;
    }
  }

  async function saveTag(input: TagInput, id?: string): Promise<Tag> {
    const saved = id ? await updateTag(id, input) : await createTag(input);
    const idx = tags.value.findIndex((t) => t.id === saved.id);
    if (idx >= 0) {
      tags.value[idx] = saved;
    } else {
      tags.value.push(saved);
    }
    tags.value.sort((a, b) => a.name_es.localeCompare(b.name_es, "es", { sensitivity: "base" }));
    return saved;
  }

  async function deleteTag(id: string): Promise<boolean> {
    const removed = await apiDeleteTag(id);
    if (removed) {
      tags.value = tags.value.filter((t) => t.id !== id);
    }
    return removed;
  }

  async function saveStorageRoot(
    input: StorageRootInput,
    id?: string,
  ): Promise<StorageRoot> {
    const saved = id
      ? await updateStorageRoot(id, input)
      : await createStorageRoot(input);
    const idx = storageRoots.value.findIndex((r) => r.id === saved.id);
    if (idx >= 0) {
      storageRoots.value[idx] = saved;
    } else {
      storageRoots.value.push(saved);
    }
    storageRoots.value.sort((a, b) => a.name.localeCompare(b.name, "es", { sensitivity: "base" }));
    return saved;
  }

  async function deleteStorageRoot(id: string): Promise<boolean> {
    const removed = await apiDeleteStorageRoot(id);
    if (removed) {
      storageRoots.value = storageRoots.value.filter((r) => r.id !== id);
    }
    return removed;
  }

  return {
    tags,
    storageRoots,
    tagMap,
    storageRootMap,
    loading,
    loaded,
    loadCoreData,
    saveTag,
    deleteTag,
    saveStorageRoot,
    deleteStorageRoot,
  };
});
