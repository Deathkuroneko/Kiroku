<script setup lang="ts">
import { computed, ref } from "vue";
import { useToast } from "primevue/usetoast";
import {
  Check,
  ChevronDown,
  ChevronRight,
  Code2,
  Copy,
  FileText,
} from "@lucide/vue";

import type { TechSnippetBlockDto } from "@/types/tech";
import { highlightCodeSafe } from "@/features/tech/utils/highlightCode";

const props = defineProps<{
  block: TechSnippetBlockDto;
}>();

const emit = defineEmits<{
  toggleCollapse: [blockId: string];
}>();

const toast = useToast();
const copied = ref(false);

const highlighted = computed(() =>
  props.block.block_type === "code"
    ? highlightCodeSafe(props.block.content, props.block.language)
    : null,
);

const lineNumbers = computed(() => {
  const count = highlighted.value?.lineCount ?? 1;
  return Array.from({ length: count }, (_, i) => i + 1);
});

async function handleCopy() {
  try {
    await navigator.clipboard.writeText(props.block.content);
    copied.value = true;
    setTimeout(() => {
      copied.value = false;
    }, 1800);
  } catch (err) {
    toast.add({
      severity: "error",
      summary: "No se pudo copiar",
      detail: err instanceof Error ? err.message : String(err),
      life: 3000,
    });
  }
}
</script>

<template>
  <!-- Code Block (Always Dark High-Contrast Surface) -->
  <div
    v-if="block.block_type === 'code'"
    class="overflow-hidden rounded-lg border border-slate-700/80 bg-[#1c2128] text-slate-100"
  >
    <div
      class="flex items-center justify-between gap-2 border-b border-slate-700/80 bg-[#22272e] px-3 py-1.5 text-xs"
    >
      <button
        type="button"
        class="flex min-w-0 flex-1 cursor-pointer items-center gap-2 text-left text-slate-200 hover:text-white"
        @click="emit('toggleCollapse', block.id)"
      >
        <ChevronRight v-if="block.is_collapsed" class="h-3.5 w-3.5 shrink-0 text-slate-400" />
        <ChevronDown v-else class="h-3.5 w-3.5 shrink-0 text-slate-400" />
        <Code2 class="h-3.5 w-3.5 shrink-0 text-sky-400" />
        <span class="truncate font-medium">
          {{ block.title || "Código" }}
        </span>
        <span
          class="shrink-0 rounded bg-slate-700/80 px-1.5 py-0.5 font-mono text-[10px] text-slate-300 uppercase"
        >
          {{ block.language || highlighted?.detectedLanguage || "code" }}
        </span>
      </button>

      <button
        type="button"
        class="inline-flex shrink-0 cursor-pointer items-center gap-1 rounded-md border border-slate-600/80 bg-slate-800 px-2 py-1 text-[11px] font-medium text-slate-200 transition-colors hover:bg-slate-700"
        @click.stop="handleCopy"
      >
        <Check v-if="copied" class="h-3 w-3 text-emerald-400" />
        <Copy v-else class="h-3 w-3" />
        <span>{{ copied ? "Copiado" : "Copiar" }}</span>
      </button>
    </div>

    <div
      v-if="!block.is_collapsed"
      class="flex overflow-x-auto font-mono text-xs leading-5"
    >
      <div
        aria-hidden="true"
        class="select-none border-r border-slate-700/60 bg-[#181c22] px-2.5 py-2.5 text-right text-[11px] text-slate-500"
      >
        <div v-for="n in lineNumbers" :key="n">{{ n }}</div>
      </div>
      <!-- eslint-disable-next-line vue/no-v-html -->
      <pre class="m-0 flex-1 p-2.5 text-xs leading-5"><code class="hljs !bg-transparent !p-0" v-html="highlighted?.html" /></pre>
    </div>
  </div>

  <!-- Text / Note Block -->
  <div
    v-else
    class="overflow-hidden rounded-lg border border-surface-200 bg-surface-50/80 dark:border-surface-800 dark:bg-surface-950/60"
  >
    <div
      class="flex items-center justify-between gap-2 border-b border-surface-200/80 px-3 py-1.5 text-xs dark:border-surface-800"
    >
      <button
        type="button"
        class="flex min-w-0 flex-1 cursor-pointer items-center gap-2 text-left text-surface-700 hover:text-surface-900 dark:text-surface-200 dark:hover:text-white"
        @click="emit('toggleCollapse', block.id)"
      >
        <ChevronRight v-if="block.is_collapsed" class="h-3.5 w-3.5 shrink-0 text-surface-400" />
        <ChevronDown v-else class="h-3.5 w-3.5 shrink-0 text-surface-400" />
        <FileText class="h-3.5 w-3.5 shrink-0 text-amber-500" />
        <span class="truncate font-medium">{{ block.title || "Nota" }}</span>
      </button>

      <button
        type="button"
        class="inline-flex shrink-0 cursor-pointer items-center gap-1 rounded-md border border-surface-300 bg-surface-0 px-2 py-1 text-[11px] font-medium text-surface-700 transition-colors hover:bg-surface-100 dark:border-surface-700 dark:bg-surface-800 dark:text-surface-200 dark:hover:bg-surface-700"
        @click.stop="handleCopy"
      >
        <Check v-if="copied" class="h-3 w-3 text-emerald-500" />
        <Copy v-else class="h-3 w-3" />
        <span>{{ copied ? "Copiado" : "Copiar" }}</span>
      </button>
    </div>

    <div
      v-if="!block.is_collapsed"
      class="whitespace-pre-wrap px-3.5 py-2.5 text-xs leading-relaxed text-surface-700 select-text dark:text-surface-200"
    >
      {{ block.content }}
    </div>
  </div>
</template>
