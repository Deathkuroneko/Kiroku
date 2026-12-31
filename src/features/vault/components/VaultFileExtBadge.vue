<script setup lang="ts">
import { computed } from "vue";
import type { VaultExecutionType } from "@/types/vault";
import { resolveVaultFileIcon } from "@/features/vault/utils/vaultFileIcon";

const props = withDefaults(
  defineProps<{
    fileExt?: string | null;
    fileName?: string | null;
    executionType?: VaultExecutionType | null;
    size?: "sm" | "md";
  }>(),
  {
    fileExt: null,
    fileName: null,
    executionType: null,
    size: "sm",
  },
);

const meta = computed(() =>
  resolveVaultFileIcon(props.fileExt, props.fileName, props.executionType),
);
</script>

<template>
  <span
    v-if="meta.extLabel"
    :class="[
      'inline-flex items-center gap-1 rounded-md border font-mono font-semibold leading-none',
      size === 'md' ? 'px-2 py-0.5 text-[11px]' : 'px-1.5 py-0.5 text-[10px]',
      meta.badgeClass,
    ]"
    :title="`${meta.label} (${meta.extLabel})`"
  >
    <component :is="meta.icon" class="h-3.5 w-3.5 shrink-0" :stroke-width="2" />
    <span>{{ meta.extLabel }}</span>
  </span>
</template>
