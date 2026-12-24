<script setup lang="ts">
import { computed } from "vue";
import type { Tag } from "@/types/core";
import { getTagColorStyle } from "@/shared/constants/tagColors";

const props = withDefaults(
  defineProps<{
    label?: string;
    color?: string | null;
    size?: "sm" | "md";
    tag?: Tag | null;
    showMultilingualTooltip?: boolean;
  }>(),
  {
    label: "",
    color: "blue",
    size: "sm",
    tag: null,
    showMultilingualTooltip: false,
  },
);

const displayLabel = computed(() => props.tag?.name_es ?? props.label);
const colorStyle = computed(() => getTagColorStyle(props.tag?.color ?? props.color));

const tooltipText = computed(() => {
  if (!props.showMultilingualTooltip || !props.tag) return undefined;
  const parts: string[] = [`ES: ${props.tag.name_es}`];
  if (props.tag.name_en) parts.push(`EN: ${props.tag.name_en}`);
  if (props.tag.name_jp) parts.push(`JP: ${props.tag.name_jp}`);
  if (props.tag.name_romaji) parts.push(`Romaji: ${props.tag.name_romaji}`);
  if (props.tag.aliases_text) parts.push(`Alias: ${props.tag.aliases_text}`);
  return parts.join(" · ");
});
</script>

<template>
  <span
    v-tooltip.top="tooltipText"
    :class="[
      'inline-flex max-w-full items-center gap-1.5 rounded-full border font-medium leading-none select-none',
      colorStyle.badgeClass,
      size === 'sm' ? 'px-2 py-0.5 text-[11px]' : 'px-2.5 py-1 text-xs',
    ]"
  >
    <span :class="['h-1.5 w-1.5 shrink-0 rounded-full', colorStyle.dotClass]" />
    <span class="truncate">{{ displayLabel }}</span>
  </span>
</template>
