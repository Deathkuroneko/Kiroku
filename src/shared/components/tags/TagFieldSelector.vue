<script setup lang="ts">
import { computed, ref } from "vue";
import Button from "primevue/button";
import { Plus, X } from "@lucide/vue";

import type { Tag } from "@/types/core";
import { useCoreStore } from "@/stores/useCoreStore";
import { getTagColorStyle } from "@/shared/constants/tagColors";
import TagPickerDialog from "@/shared/components/tags/TagPickerDialog.vue";

const props = withDefaults(
  defineProps<{
    modelValue: string[];
    label?: string;
  }>(),
  {
    label: "Tags",
  },
);

const emit = defineEmits<{
  "update:modelValue": [ids: string[]];
}>();

const core = useCoreStore();
const pickerOpen = ref(false);

const selectedTags = computed<Tag[]>(() => {
  const result: Tag[] = [];
  for (const id of props.modelValue) {
    const tag = core.tagMap.get(id);
    if (tag) result.push(tag);
  }
  return result;
});

function buildTooltip(tag: Tag): string {
  const parts: string[] = [`ES: ${tag.name_es}`];
  if (tag.name_en) parts.push(`EN: ${tag.name_en}`);
  if (tag.name_jp) parts.push(`JP: ${tag.name_jp}`);
  if (tag.name_romaji) parts.push(`Romaji: ${tag.name_romaji}`);
  if (tag.aliases_text) parts.push(`Alias: ${tag.aliases_text}`);
  return parts.join(" · ");
}

function removeTag(id: string) {
  emit(
    "update:modelValue",
    props.modelValue.filter((tagId) => tagId !== id),
  );
}
</script>

<template>
  <div class="flex flex-col gap-1.5">
    <div class="flex items-center justify-between gap-2">
      <label class="text-xs font-medium text-surface-600 dark:text-surface-300">
        {{ label }}
      </label>
      <Button
        type="button"
        size="small"
        severity="secondary"
        outlined
        label="Añadir tags"
        class="!py-1 !text-xs"
        @click="pickerOpen = true"
      >
        <template #icon>
          <Plus class="h-3.5 w-3.5 shrink-0" />
        </template>
      </Button>
    </div>

    <div
      class="flex min-h-[2.25rem] flex-wrap items-center gap-1.5 rounded-lg border border-surface-200 bg-surface-50/50 px-2.5 py-1.5 dark:border-surface-800 dark:bg-surface-950/40"
    >
      <span
        v-if="selectedTags.length === 0"
        class="text-xs text-surface-400 dark:text-surface-500"
      >
        Sin tags seleccionados
      </span>

      <span
        v-for="tag in selectedTags"
        :key="tag.id"
        v-tooltip.top="buildTooltip(tag)"
        :class="[
          'inline-flex max-w-full items-center gap-1.5 rounded-full border py-0.5 pr-1 pl-2 text-[11px] font-medium leading-none select-none',
          getTagColorStyle(tag.color).badgeClass,
        ]"
      >
        <span :class="['h-1.5 w-1.5 shrink-0 rounded-full', getTagColorStyle(tag.color).dotClass]" />
        <span class="truncate">{{ tag.name_es }}</span>
        <button
          type="button"
          class="flex h-4 w-4 shrink-0 cursor-pointer items-center justify-center rounded-full opacity-70 transition-colors hover:bg-black/15 hover:opacity-100 dark:hover:bg-white/15"
          :aria-label="`Quitar tag ${tag.name_es}`"
          @click="removeTag(tag.id)"
        >
          <X class="h-2.5 w-2.5" />
        </button>
      </span>
    </div>

    <TagPickerDialog
      v-model:visible="pickerOpen"
      :model-value="modelValue"
      @update:model-value="(ids: string[]) => emit('update:modelValue', ids)"
    />
  </div>
</template>
