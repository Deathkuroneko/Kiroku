<script setup lang="ts">
import { ref } from "vue";
import { useToast } from "primevue/usetoast";
import Button from "primevue/button";
import InputText from "primevue/inputtext";
import { Globe, Plus } from "@lucide/vue";

import type { Tag } from "@/types/core";
import { useCoreStore } from "@/stores/useCoreStore";
import { TAG_COLORS } from "@/shared/constants/tagColors";

const props = defineProps<{
  fallbackName?: string;
}>();

const emit = defineEmits<{
  created: [tag: Tag];
  openMultilingual: [initialName: string];
}>();

const core = useCoreStore();
const toast = useToast();

const quickName = ref("");
const quickColor = ref("blue");
const creating = ref(false);

async function createWithName(overrideName?: string) {
  const name = (overrideName ?? quickName.value).trim();
  if (!name || creating.value) return;

  creating.value = true;
  try {
    const saved = await core.saveTag({
      name_es: name,
      color: quickColor.value,
      name_en: null,
      name_jp: null,
      name_romaji: null,
      aliases_text: null,
    });
    quickName.value = "";
    emit("created", saved);
    toast.add({
      severity: "success",
      summary: "Tag creado y seleccionado",
      detail: saved.name_es,
      life: 2200,
    });
  } catch (err) {
    toast.add({
      severity: "error",
      summary: "Error creando tag",
      detail: err instanceof Error ? err.message : String(err),
      life: 3500,
    });
  } finally {
    creating.value = false;
  }
}

function reset() {
  quickName.value = "";
  quickColor.value = "blue";
}

defineExpose({ createWithName, reset, creating });
</script>

<template>
  <div
    class="flex flex-col gap-2.5 rounded-xl border border-surface-200 bg-surface-50/70 p-2.5 dark:border-surface-800 dark:bg-surface-950/60"
  >
    <div class="flex flex-wrap items-center gap-2">
      <InputText
        v-model="quickName"
        size="small"
        placeholder="Nuevo tag..."
        class="min-w-40 flex-1 !text-xs"
        @keydown.enter.prevent="createWithName()"
      />

      <div class="flex items-center gap-1" role="radiogroup" aria-label="Color del tag">
        <button
          v-for="c in TAG_COLORS"
          :key="c.value"
          type="button"
          v-tooltip.top="c.label"
          :aria-label="c.label"
          :class="[
            'flex h-6 w-6 cursor-pointer items-center justify-center rounded-full border transition-transform',
            quickColor === c.value
              ? 'scale-110 border-primary-500 ring-2 ring-primary-500/30'
              : 'border-surface-300/80 hover:scale-105 dark:border-surface-700',
          ]"
          @click="quickColor = c.value"
        >
          <span :class="['h-3 w-3 rounded-full', c.dotClass]" />
        </button>
      </div>

      <Button
        type="button"
        size="small"
        severity="primary"
        :disabled="!quickName.trim()"
        :loading="creating"
        aria-label="Crear tag rápido"
        title="Crear y seleccionar tag"
        @click="createWithName()"
      >
        <template #icon>
          <Plus class="h-3.5 w-3.5 shrink-0" />
        </template>
      </Button>

      <Button
        type="button"
        size="small"
        severity="secondary"
        text
        label="Multilingüe..."
        @click="emit('openMultilingual', quickName.trim() || props.fallbackName?.trim() || '')"
      >
        <template #icon>
          <Globe class="h-3.5 w-3.5 shrink-0" />
        </template>
      </Button>
    </div>
  </div>
</template>
