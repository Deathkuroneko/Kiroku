<script setup lang="ts">
import { computed } from "vue";
import type { VaultExecutionType } from "@/types/vault";
import { resolveVaultFileIcon } from "@/features/vault/utils/vaultFileIcon";

const props = withDefaults(
  defineProps<{
    fileExt?: string | null;
    fileName?: string | null;
    executionType?: VaultExecutionType | null;
    size?: "sm" | "md" | "lg";
  }>(),
  {
    fileExt: null,
    fileName: null,
    executionType: null,
    size: "md",
  },
);

const meta = computed(() =>
  resolveVaultFileIcon(props.fileExt, props.fileName, props.executionType),
);

const iconSizeClass = computed(() => {
  if (props.size === "sm") return "h-5 w-5";
  if (props.size === "lg") return "h-11 w-11";
  return "h-9 w-9";
});
</script>

<template>
  <div
    :class="[
      'flex h-full w-full flex-col items-center justify-center rounded-lg transition-colors',
      size === 'sm' ? 'gap-0.5 px-1' : 'gap-2 px-3 py-4',
      meta.bgClass,
    ]"
    :title="meta.extLabel ? `${meta.label} (${meta.extLabel})` : meta.label"
  >
    <component :is="meta.icon" :class="[iconSizeClass, meta.iconClass]" :stroke-width="1.75" />
    <span
      v-if="meta.extLabel"
      :class="[
        'rounded border font-mono font-semibold tracking-wide',
        size === 'sm' ? 'px-1 py-0 text-[9px] leading-tight' : 'px-2 py-0.5 text-[10px]',
        meta.badgeClass,
      ]"
    >
      {{ meta.extLabel }}
    </span>
  </div>
</template>
