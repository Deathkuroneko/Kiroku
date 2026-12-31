<script setup lang="ts">
import Button from "primevue/button";
import { Eraser, FilePenLine } from "@lucide/vue";

defineProps<{
  visible: boolean;
  restored: boolean;
}>();

const emit = defineEmits<{
  clear: [];
}>();
</script>

<template>
  <div
    v-if="visible"
    class="inline-flex flex-wrap items-center gap-1.5 rounded-lg border border-amber-500/35 bg-amber-500/10 px-2 py-0.5 text-[11px] font-medium text-amber-800 dark:border-amber-400/30 dark:bg-amber-400/12 dark:text-amber-300"
  >
    <FilePenLine class="h-3 w-3 shrink-0" />
    <span>{{ restored ? "Borrador restaurado" : "Borrador activo" }}</span>
    <Button
      type="button"
      size="small"
      severity="secondary"
      text
      label="Limpiar borrador"
      class="!px-1.5 !py-0.5 !text-[11px]"
      @click="emit('clear')"
    >
      <template #icon>
        <Eraser class="h-3 w-3 shrink-0" />
      </template>
    </Button>
  </div>
</template>
