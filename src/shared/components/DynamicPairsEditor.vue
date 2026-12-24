<script setup lang="ts">
import Button from "primevue/button";
import InputText from "primevue/inputtext";
import { Plus, Trash2 } from "@lucide/vue";

export interface PairItem {
  first: string;
  second: string;
}

const props = withDefaults(
  defineProps<{
    modelValue: PairItem[];
    title: string;
    firstPlaceholder: string;
    secondPlaceholder: string;
    addLabel?: string;
  }>(),
  {
    addLabel: "Agregar",
  },
);

const emit = defineEmits<{
  "update:modelValue": [value: PairItem[]];
}>();

function addRow() {
  emit("update:modelValue", [...props.modelValue, { first: "", second: "" }]);
}

function updateRow(idx: number, field: "first" | "second", value: string) {
  const next = props.modelValue.map((item, i) =>
    i === idx ? { ...item, [field]: value } : item,
  );
  emit("update:modelValue", next);
}

function removeRow(idx: number) {
  emit(
    "update:modelValue",
    props.modelValue.filter((_, i) => i !== idx),
  );
}
</script>

<template>
  <div class="flex flex-col gap-2">
    <div class="flex items-center justify-between">
      <span class="text-xs font-medium text-surface-600 dark:text-surface-300">
        {{ title }}
      </span>
      <Button
        type="button"
        size="small"
        severity="secondary"
        text
        :label="addLabel"
        @click="addRow"
      >
        <template #icon>
          <Plus class="h-3.5 w-3.5 shrink-0" />
        </template>
      </Button>
    </div>

    <p
      v-if="modelValue.length === 0"
      class="text-[11px] text-surface-400 dark:text-surface-500"
    >
      Sin elementos agregados.
    </p>

    <div v-else class="flex flex-col gap-2">
      <div
        v-for="(pair, idx) in modelValue"
        :key="idx"
        class="flex items-center gap-1.5"
      >
        <InputText
          :model-value="pair.first"
          size="small"
          :placeholder="firstPlaceholder"
          class="w-2/5 !text-xs"
          @update:model-value="(v) => updateRow(idx, 'first', v ?? '')"
        />
        <InputText
          :model-value="pair.second"
          size="small"
          :placeholder="secondPlaceholder"
          class="flex-1 !text-xs"
          @update:model-value="(v) => updateRow(idx, 'second', v ?? '')"
        />
        <Button
          type="button"
          text
          rounded
          size="small"
          severity="danger"
          aria-label="Eliminar fila"
          @click="removeRow(idx)"
        >
          <template #icon>
            <Trash2 class="h-3.5 w-3.5" />
          </template>
        </Button>
      </div>
    </div>
  </div>
</template>
