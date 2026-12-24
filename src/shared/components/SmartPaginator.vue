<script setup lang="ts">
import { computed, ref, watch } from "vue";
import Button from "primevue/button";
import InputText from "primevue/inputtext";
import Select from "primevue/select";
import { ChevronLeft, ChevronRight, CornerDownLeft } from "@lucide/vue";

const props = withDefaults(
  defineProps<{
    total: number;
    page: number;
    pageSize: number;
    pageSizeOptions?: number[];
  }>(),
  {
    pageSizeOptions: () => [10, 20, 30, 50],
  },
);

const emit = defineEmits<{
  "update:page": [value: number];
  "update:pageSize": [value: number];
}>();

const jumpInput = ref("");

const totalPages = computed(() =>
  props.total <= 0 ? 0 : Math.ceil(props.total / Math.max(1, props.pageSize)),
);

const rangeStart = computed(() =>
  props.total === 0 ? 0 : (props.page - 1) * props.pageSize + 1,
);

const rangeEnd = computed(() =>
  Math.min(props.total, props.page * props.pageSize),
);

type PageToken = number | "ellipsis-left" | "ellipsis-right";

const pageTokens = computed<PageToken[]>(() => {
  const tp = totalPages.value;
  if (tp <= 1) return tp === 1 ? [1] : [];
  if (tp <= 7) {
    return Array.from({ length: tp }, (_, i) => i + 1);
  }

  const cur = Math.min(Math.max(1, props.page), tp);
  const tokens: PageToken[] = [1];

  const start = Math.max(2, cur - 1);
  const end = Math.min(tp - 1, cur + 1);

  if (start > 2) {
    tokens.push("ellipsis-left");
  }
  for (let p = start; p <= end; p++) {
    tokens.push(p);
  }
  if (end < tp - 1) {
    tokens.push("ellipsis-right");
  }
  tokens.push(tp);
  return tokens;
});

watch(
  () => props.page,
  () => {
    jumpInput.value = "";
  },
);

function goToPage(target: number) {
  if (totalPages.value === 0) return;
  const clamped = Math.min(Math.max(1, Math.trunc(target)), totalPages.value);
  if (clamped !== props.page) {
    emit("update:page", clamped);
  }
}

function handleJumpSubmit() {
  const parsed = Number.parseInt(jumpInput.value.trim(), 10);
  if (Number.isNaN(parsed) || totalPages.value === 0) return;
  goToPage(parsed);
  jumpInput.value = "";
}

function handlePageSizeChange(nextSize: number) {
  emit("update:pageSize", nextSize);
}
</script>

<template>
  <div
    class="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-surface-200 bg-surface-0 px-3.5 py-2.5 text-xs dark:border-surface-800 dark:bg-surface-900"
  >
    <!-- Range indicator + page size -->
    <div class="flex flex-wrap items-center gap-3">
      <span class="text-surface-600 dark:text-surface-300">
        <template v-if="total > 0">
          Mostrando
          <strong class="font-semibold text-surface-900 dark:text-surface-100">
            {{ rangeStart }}–{{ rangeEnd }}
          </strong>
          de
          <strong class="font-semibold text-surface-900 dark:text-surface-100">
            {{ total }}
          </strong>
        </template>
        <template v-else>Sin resultados</template>
      </span>

      <div class="flex items-center gap-1.5">
        <span class="text-surface-500 dark:text-surface-400">Por pág.</span>
        <Select
          :model-value="pageSize"
          :options="pageSizeOptions"
          size="small"
          class="!w-20"
          @update:model-value="handlePageSizeChange"
        />
      </div>
    </div>

    <!-- Numeric pages + direct jump -->
    <div v-if="totalPages > 1" class="flex flex-wrap items-center gap-2">
      <div class="flex items-center gap-1">
        <Button
          text
          rounded
          size="small"
          severity="secondary"
          :disabled="page <= 1"
          aria-label="Página anterior"
          @click="goToPage(page - 1)"
        >
          <template #icon>
            <ChevronLeft class="h-4 w-4" />
          </template>
        </Button>

        <template v-for="token in pageTokens" :key="String(token)">
          <span
            v-if="typeof token === 'string'"
            class="px-1.5 text-surface-400 select-none dark:text-surface-500"
          >
            …
          </span>
          <button
            v-else
            type="button"
            :class="[
              'flex h-7 min-w-7 cursor-pointer items-center justify-center rounded-md px-2 text-xs font-medium transition-colors',
              token === page
                ? 'bg-primary-500 text-white shadow-xs'
                : 'text-surface-600 hover:bg-surface-100 hover:text-surface-900 dark:text-surface-300 dark:hover:bg-surface-800 dark:hover:text-surface-100',
            ]"
            @click="goToPage(token)"
          >
            {{ token }}
          </button>
        </template>

        <Button
          text
          rounded
          size="small"
          severity="secondary"
          :disabled="page >= totalPages"
          aria-label="Página siguiente"
          @click="goToPage(page + 1)"
        >
          <template #icon>
            <ChevronRight class="h-4 w-4" />
          </template>
        </Button>
      </div>

      <!-- Direct page jump -->
      <form
        class="flex items-center gap-1.5 border-l border-surface-200 pl-2.5 dark:border-surface-800"
        @submit.prevent="handleJumpSubmit"
      >
        <label
          for="smart-paginator-jump"
          class="text-surface-500 dark:text-surface-400"
        >
          Ir a pág.
        </label>
        <InputText
          id="smart-paginator-jump"
          v-model="jumpInput"
          type="number"
          :min="1"
          :max="totalPages"
          size="small"
          :placeholder="`1–${totalPages}`"
          class="!w-18 !px-2 !py-1 !text-center !text-xs"
        />
        <Button
          type="submit"
          text
          rounded
          size="small"
          severity="secondary"
          aria-label="Saltar a página"
          v-tooltip.top="'Saltar a página'"
        >
          <template #icon>
            <CornerDownLeft class="h-3.5 w-3.5" />
          </template>
        </Button>
      </form>
    </div>
  </div>
</template>
