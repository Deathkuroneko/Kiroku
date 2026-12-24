<script setup lang="ts">
import { computed, watch } from "vue";
import { useToast } from "primevue/usetoast";
import ProgressBar from "primevue/progressbar";
import { Image as ImageIcon, Loader2 } from "@lucide/vue";

import { useUploadQueueStore } from "@/stores/useUploadQueueStore";

const queue = useUploadQueueStore();
const toast = useToast();

const primaryJob = computed(() => queue.activeJobs[0] ?? null);
const extraCount = computed(() => Math.max(0, queue.activeJobs.length - 1));

watch(
  () => queue.lastNotice?.id,
  () => {
    const notice = queue.lastNotice;
    if (!notice) return;
    toast.add({
      severity: notice.severity,
      summary: notice.summary,
      detail: notice.detail,
      life: notice.severity === "error" ? 4500 : 3200,
    });
  },
);
</script>

<template>
  <Transition
    enter-active-class="transition-all duration-200 ease-out"
    enter-from-class="translate-y-2 opacity-0"
    enter-to-class="translate-y-0 opacity-100"
    leave-active-class="transition-all duration-150 ease-in"
    leave-from-class="translate-y-0 opacity-100"
    leave-to-class="translate-y-2 opacity-0"
  >
    <div
      v-if="primaryJob"
      class="fixed bottom-4 left-4 z-50 flex w-72 flex-col gap-1.5 rounded-xl border border-surface-200 bg-surface-0/95 p-3 shadow-lg backdrop-blur-sm dark:border-surface-700 dark:bg-surface-900/95"
    >
      <div class="flex items-center justify-between gap-2 text-xs">
        <span class="flex min-w-0 items-center gap-1.5 font-semibold text-surface-800 dark:text-surface-100">
          <Loader2 class="h-3.5 w-3.5 shrink-0 animate-spin text-primary-500" />
          <ImageIcon class="h-3.5 w-3.5 shrink-0 text-surface-400" />
          <span class="truncate">{{ primaryJob.label }}</span>
        </span>
        <span class="shrink-0 font-mono text-[11px] font-semibold text-primary-600 dark:text-primary-400">
          {{ primaryJob.percent }}%
        </span>
      </div>

      <ProgressBar :value="primaryJob.percent" :show-value="false" class="!h-1.5" />

      <div class="flex items-center justify-between gap-2 text-[11px] text-surface-500 dark:text-surface-400">
        <span class="truncate">{{ primaryJob.stage }}</span>
        <span
          v-if="extraCount > 0"
          class="shrink-0 rounded-full bg-surface-200/80 px-1.5 py-0.5 text-[10px] font-semibold dark:bg-surface-800"
        >
          +{{ extraCount }} en cola
        </span>
      </div>
    </div>
  </Transition>
</template>
