<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { useConfirm } from "primevue/useconfirm";
import { useToast } from "primevue/usetoast";
import Button from "primevue/button";
import Dialog from "primevue/dialog";
import InputText from "primevue/inputtext";
import { Check, Pencil, Plus, Search, Trash2, X } from "@lucide/vue";

import type { Tag } from "@/types/core";
import { useCoreStore } from "@/stores/useCoreStore";
import { getTagColorStyle } from "@/shared/constants/tagColors";
import { normalizeSearchText } from "@/shared/utils/textNormalize";
import TagQuickCreateBar from "@/shared/components/tags/TagQuickCreateBar.vue";
import TagFormDialog from "@/features/settings/components/TagFormDialog.vue";

const props = defineProps<{
  visible: boolean;
  modelValue: string[];
}>();

const emit = defineEmits<{
  "update:visible": [value: boolean];
  "update:modelValue": [ids: string[]];
}>();

const core = useCoreStore();
const confirm = useConfirm();
const toast = useToast();

const searchQuery = ref("");
const quickBarRef = ref<InstanceType<typeof TagQuickCreateBar> | null>(null);
const tagFormOpen = ref(false);
const editingTag = ref<Tag | null>(null);
const advancedInitialName = ref("");

watch(
  () => props.visible,
  (open) => {
    if (open) {
      searchQuery.value = "";
      quickBarRef.value?.reset();
    }
  },
);

const selectedSet = computed(() => new Set(props.modelValue));
const normalizedQuery = computed(() => normalizeSearchText(searchQuery.value));

interface TagDisplayEntry {
  tag: Tag;
  matchedAlias: string | null;
}

const filteredEntries = computed<TagDisplayEntry[]>(() => {
  const q = normalizedQuery.value;
  const result: TagDisplayEntry[] = [];

  for (const tag of core.tags) {
    if (!q) {
      result.push({ tag, matchedAlias: null });
      continue;
    }

    if (normalizeSearchText(tag.name_es).includes(q)) {
      result.push({ tag, matchedAlias: null });
      continue;
    }

    const candidates = [
      tag.name_en,
      tag.name_jp,
      tag.name_romaji,
      ...(tag.aliases_text ? tag.aliases_text.split(",").map((a) => a.trim()) : []),
    ].filter((c): c is string => Boolean(c && c.trim().length > 0));

    const matched = candidates.find((c) => normalizeSearchText(c).includes(q));
    if (matched) {
      result.push({ tag, matchedAlias: matched });
    }
  }

  return result;
});

function toggleTag(id: string) {
  const next = new Set(props.modelValue);
  if (next.has(id)) next.delete(id);
  else next.add(id);
  emit("update:modelValue", Array.from(next));
}

function selectTagId(id: string) {
  if (!selectedSet.value.has(id)) {
    emit("update:modelValue", [...props.modelValue, id]);
  }
}

function handleQuickCreated(saved: Tag) {
  selectTagId(saved.id);
  if (
    searchQuery.value.trim() &&
    normalizeSearchText(saved.name_es) === normalizedQuery.value
  ) {
    searchQuery.value = "";
  }
}

function openCreateMultilingual(initialName: string) {
  editingTag.value = null;
  advancedInitialName.value = initialName;
  tagFormOpen.value = true;
}

function openEditTag(tag: Tag) {
  editingTag.value = tag;
  advancedInitialName.value = "";
  tagFormOpen.value = true;
}

function handleTagFormSaved(savedTag: Tag) {
  if (!editingTag.value) {
    selectTagId(savedTag.id);
    quickBarRef.value?.reset();
  }
}

function confirmDeleteTag(tag: Tag) {
  confirm.require({
    header: "Eliminar tag global",
    message: `¿Eliminar el tag global «${tag.name_es}»? Se quitará de todas las fichas que lo usen.`,
    acceptLabel: "Eliminar",
    rejectLabel: "Cancelar",
    acceptClass: "p-button-danger p-button-sm",
    rejectClass: "p-button-secondary p-button-text p-button-sm",
    accept: async () => {
      try {
        await core.deleteTag(tag.id);
        if (selectedSet.value.has(tag.id)) {
          emit(
            "update:modelValue",
            props.modelValue.filter((id) => id !== tag.id),
          );
        }
        toast.add({
          severity: "success",
          summary: "Tag eliminado",
          detail: tag.name_es,
          life: 2500,
        });
      } catch (err) {
        toast.add({
          severity: "error",
          summary: "Error eliminando tag",
          detail: err instanceof Error ? err.message : String(err),
          life: 3800,
        });
      }
    },
  });
}
</script>

<template>
  <Dialog
    :visible="visible"
    modal
    class="w-full max-w-2xl"
    @update:visible="(val: boolean) => emit('update:visible', val)"
  >
    <template #header>
      <div class="flex flex-wrap items-center gap-2.5">
        <span class="text-base font-semibold text-surface-900 dark:text-surface-100">
          Seleccionar tags
        </span>
        <span
          class="rounded-full bg-primary-500/15 px-2.5 py-0.5 text-[11px] font-semibold text-primary-700 dark:bg-primary-400/15 dark:text-primary-300"
        >
          {{ modelValue.length }} {{ modelValue.length === 1 ? "seleccionado" : "seleccionados" }}
        </span>
      </div>
    </template>

    <div class="flex flex-col gap-3.5">
      <!-- Instant Multilingual Search -->
      <div class="relative">
        <Search class="pointer-events-none absolute top-1/2 left-3 h-3.5 w-3.5 -translate-y-1/2 text-surface-400" />
        <InputText
          v-model="searchQuery"
          size="small"
          placeholder="Buscar por ES, EN, JP, Romaji o alias..."
          class="w-full !pr-8 !pl-8 !text-xs"
          autofocus
        />
        <button
          v-if="searchQuery"
          type="button"
          class="absolute top-1/2 right-2 flex h-5 w-5 -translate-y-1/2 cursor-pointer items-center justify-center rounded-full text-surface-400 hover:bg-surface-200 hover:text-surface-700 dark:hover:bg-surface-700 dark:hover:text-surface-200"
          aria-label="Limpiar búsqueda"
          @click="searchQuery = ''"
        >
          <X class="h-3 w-3" />
        </button>
      </div>

      <!-- Visual Chip Cloud -->
      <div
        class="max-h-72 min-h-[9rem] overflow-y-auto rounded-xl border border-surface-200 bg-surface-50/60 p-3 dark:border-surface-800 dark:bg-surface-950/50"
      >
        <div
          v-if="filteredEntries.length === 0"
          class="flex flex-col items-center justify-center gap-2.5 py-8 text-center"
        >
          <p class="text-xs text-surface-500 dark:text-surface-400">
            {{ core.tags.length === 0 ? "Aún no hay tags globales creados." : "Sin coincidencias" }}
          </p>
          <Button
            v-if="searchQuery.trim()"
            type="button"
            size="small"
            severity="secondary"
            outlined
            :label="`Crear «${searchQuery.trim()}»`"
            @click="quickBarRef?.createWithName(searchQuery.trim())"
          >
            <template #icon>
              <Plus class="h-3.5 w-3.5 shrink-0" />
            </template>
          </Button>
        </div>

        <div v-else class="flex flex-wrap gap-2">
          <div
            v-for="{ tag, matchedAlias } in filteredEntries"
            :key="tag.id"
            role="button"
            tabindex="0"
            :class="[
              'group inline-flex max-w-full cursor-pointer items-center gap-1.5 rounded-full border py-1 pr-1.5 pl-2.5 text-xs font-medium transition-all select-none',
              selectedSet.has(tag.id)
                ? getTagColorStyle(tag.color).selectedChipClass
                : 'border-surface-300/80 bg-surface-0 text-surface-700 hover:border-surface-400 hover:bg-surface-100 dark:border-surface-700 dark:bg-surface-900 dark:text-surface-200 dark:hover:border-surface-600 dark:hover:bg-surface-800',
            ]"
            @click="toggleTag(tag.id)"
            @keydown.enter.prevent="toggleTag(tag.id)"
            @keydown.space.prevent="toggleTag(tag.id)"
          >
            <Check v-if="selectedSet.has(tag.id)" class="h-3 w-3 shrink-0" :stroke-width="2.5" />
            <span
              v-else
              :class="['h-2 w-2 shrink-0 rounded-full', getTagColorStyle(tag.color).dotClass]"
            />
            <span class="truncate">{{ tag.name_es }}</span>
            <span v-if="matchedAlias" class="truncate text-[10px] opacity-75">
              ({{ matchedAlias }})
            </span>

            <span class="ml-0.5 inline-flex items-center gap-0.5 border-l border-current/15 pl-1">
              <button
                type="button"
                class="flex h-5 w-5 cursor-pointer items-center justify-center rounded-full opacity-65 transition-colors hover:bg-black/10 hover:opacity-100 dark:hover:bg-white/15"
                title="Editar tag (ES/EN/JP/Romaji/color)"
                aria-label="Editar tag"
                @click.stop="openEditTag(tag)"
              >
                <Pencil class="h-3 w-3" />
              </button>
              <button
                type="button"
                class="flex h-5 w-5 cursor-pointer items-center justify-center rounded-full opacity-65 transition-colors hover:bg-rose-500/20 hover:text-rose-600 hover:opacity-100 dark:hover:text-rose-300"
                title="Eliminar tag global"
                aria-label="Eliminar tag"
                @click.stop="confirmDeleteTag(tag)"
              >
                <Trash2 class="h-3 w-3" />
              </button>
            </span>
          </div>
        </div>
      </div>

      <!-- Integrated Quick-Create Bar -->
      <TagQuickCreateBar
        ref="quickBarRef"
        :fallback-name="searchQuery"
        @created="handleQuickCreated"
        @open-multilingual="openCreateMultilingual"
      />
    </div>

    <template #footer>
      <div class="flex w-full items-center justify-end gap-2">
        <Button
          type="button"
          size="small"
          label="Listo"
          @click="emit('update:visible', false)"
        />
      </div>
    </template>

    <TagFormDialog
      v-model:visible="tagFormOpen"
      :editing-tag="editingTag"
      :initial-name-es="advancedInitialName"
      @saved="handleTagFormSaved"
    />
  </Dialog>
</template>
