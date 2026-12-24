<script setup lang="ts">
import { computed, reactive, ref, watch } from "vue";
import { useToast } from "primevue/usetoast";
import Button from "primevue/button";
import Dialog from "primevue/dialog";
import InputText from "primevue/inputtext";
import MultiSelect from "primevue/multiselect";
import { Bookmark, CornerDownRight } from "@lucide/vue";

import { useTechStore } from "@/stores/useTechStore";
import { TAG_COLORS } from "@/shared/constants/tagColors";
import type { TechNodeModalTarget } from "@/features/tech/components/TechTreePanel.vue";

const props = defineProps<{
  visible: boolean;
  target: TechNodeModalTarget | null;
}>();

const emit = defineEmits<{
  "update:visible": [value: boolean];
}>();

const tech = useTechStore();
const toast = useToast();
const saving = ref(false);

const form = reactive({
  name: "",
  color: "blue",
  is_primary: true,
  linked_primary_ids: [] as string[],
});

const headerText = computed(() => {
  const t = props.target;
  if (!t) return "";
  switch (t.kind) {
    case "create-title":
      return "Nuevo Espacio";
    case "edit-title":
      return "Renombrar Espacio";
    case "create-category":
      return `Nueva Sección en "${t.title.name}"`;
    case "edit-category":
      return "Editar Sección";
    case "create-subtitle":
      return `Nuevo Tema en "${t.category.name}"`;
    case "edit-subtitle":
      return "Editar Tema";
  }
});

const isCategoryMode = computed(
  () => props.target?.kind === "create-category" || props.target?.kind === "edit-category",
);

const isSubtitleMode = computed(
  () => props.target?.kind === "create-subtitle" || props.target?.kind === "edit-subtitle",
);

const primaryOptions = computed(() => {
  const selfId = props.target?.kind === "edit-subtitle" ? props.target.subtitle.id : null;
  return tech.primarySubtitles
    .filter((p) => p.id !== selfId)
    .map((p) => ({
      id: p.id,
      label: `${p.title_name} › ${p.category_name} › ${p.name}`,
    }));
});

watch(
  () => [props.visible, props.target] as const,
  ([open, t]) => {
    if (!open || !t) return;
    if (t.kind === "edit-title") {
      form.name = t.title.name;
    } else if (t.kind === "edit-category") {
      form.name = t.category.name;
      form.color = t.category.color;
    } else if (t.kind === "edit-subtitle") {
      form.name = t.subtitle.name;
      form.is_primary = t.subtitle.is_primary;
      form.linked_primary_ids = [...t.subtitle.linked_primary_ids];
      void tech.fetchPrimarySubtitles();
    } else {
      form.name = "";
      form.color = "blue";
      form.is_primary = true;
      form.linked_primary_ids = [];
      if (t.kind === "create-subtitle") void tech.fetchPrimarySubtitles();
    }
  },
  { immediate: true },
);

async function submit() {
  const t = props.target;
  if (!t || !form.name.trim()) return;
  saving.value = true;
  try {
    const name = form.name.trim();
    if (t.kind === "create-title") {
      await tech.saveTitle(name);
    } else if (t.kind === "edit-title") {
      await tech.saveTitle(name, t.title.id);
    } else if (t.kind === "create-category") {
      await tech.saveCategory({ title_id: t.title.id, name, color: form.color });
    } else if (t.kind === "edit-category") {
      await tech.saveCategory({ title_id: t.category.title_id, name, color: form.color }, t.category.id);
    } else if (t.kind === "create-subtitle") {
      await tech.saveSubtitle({
        category_id: t.category.id,
        name,
        is_primary: form.is_primary,
        linked_primary_ids: form.is_primary ? [] : form.linked_primary_ids,
      });
    } else {
      await tech.saveSubtitle(
        {
          category_id: t.subtitle.category_id,
          name,
          is_primary: form.is_primary,
          linked_primary_ids: form.is_primary ? [] : form.linked_primary_ids,
        },
        t.subtitle.id,
      );
    }
    emit("update:visible", false);
  } catch (err) {
    toast.add({
      severity: "error",
      summary: "Error guardando nodo",
      detail: err instanceof Error ? err.message : String(err),
      life: 4000,
    });
  } finally {
    saving.value = false;
  }
}
</script>

<template>
  <Dialog
    :visible="visible"
    modal
    :header="headerText"
    class="w-full max-w-md"
    @update:visible="(val: boolean) => emit('update:visible', val)"
  >
    <form class="flex flex-col gap-3.5" @submit.prevent="submit">
      <div class="flex flex-col gap-1">
        <label class="text-xs font-medium text-surface-600 dark:text-surface-300">
          Nombre <span class="text-rose-500">*</span>
        </label>
        <InputText v-model="form.name" size="small" placeholder="Nombre..." autofocus />
      </div>

      <!-- 8-Color Category Picker -->
      <div v-if="isCategoryMode" class="flex flex-col gap-1.5">
        <label class="text-xs font-medium text-surface-600 dark:text-surface-300">Color</label>
        <div class="flex flex-wrap gap-1.5">
          <button
            v-for="c in TAG_COLORS"
            :key="c.value"
            type="button"
            :class="[
              'flex cursor-pointer items-center gap-1.5 rounded-lg border px-2.5 py-1 text-xs transition-colors',
              form.color === c.value
                ? 'border-primary-500 bg-primary-500/12 font-semibold text-primary-600 dark:text-primary-300'
                : 'border-surface-200 bg-surface-50 text-surface-600 dark:border-surface-700 dark:bg-surface-800 dark:text-surface-300',
            ]"
            @click="form.color = c.value"
          >
            <span :class="['h-2.5 w-2.5 rounded-full', c.dotClass]" />
            {{ c.label }}
          </button>
        </div>
      </div>

      <!-- Subtitle Type & Cross-Links -->
      <template v-if="isSubtitleMode">
        <div class="flex flex-col gap-1.5">
          <label class="text-xs font-medium text-surface-600 dark:text-surface-300">Tipo de tema</label>
          <div class="grid grid-cols-2 gap-2">
            <button
              type="button"
              :class="[
                'flex cursor-pointer items-center justify-center gap-1.5 rounded-lg border px-3 py-2 text-xs font-medium transition-colors',
                form.is_primary
                  ? 'border-indigo-500 bg-indigo-500/12 text-indigo-700 dark:text-indigo-300'
                  : 'border-surface-200 bg-surface-50 text-surface-600 dark:border-surface-700 dark:bg-surface-800 dark:text-surface-300',
              ]"
              @click="form.is_primary = true"
            >
              <Bookmark class="h-3.5 w-3.5 text-indigo-500 dark:text-indigo-400" />
              Tema base
            </button>
            <button
              type="button"
              :class="[
                'flex cursor-pointer items-center justify-center gap-1.5 rounded-lg border px-3 py-2 text-xs font-medium transition-colors',
                !form.is_primary
                  ? 'border-sky-500 bg-sky-500/15 text-sky-700 dark:text-sky-300'
                  : 'border-surface-200 bg-surface-50 text-surface-600 dark:border-surface-700 dark:bg-surface-800 dark:text-surface-300',
              ]"
              @click="form.is_primary = false"
            >
              <CornerDownRight class="h-3.5 w-3.5 text-sky-400" />
              Tema vinculado
            </button>
          </div>
        </div>

        <div v-if="!form.is_primary" class="flex flex-col gap-1">
          <label class="text-xs font-medium text-surface-600 dark:text-surface-300">
            Asociar con temas base
          </label>
          <MultiSelect
            v-model="form.linked_primary_ids"
            :options="primaryOptions"
            option-label="label"
            option-value="id"
            filter
            display="chip"
            size="small"
            placeholder="Seleccionar temas base relacionados..."
            class="w-full"
          />
        </div>
      </template>

      <div class="mt-1 flex justify-end gap-2">
        <Button type="button" size="small" severity="secondary" text label="Cancelar" @click="emit('update:visible', false)" />
        <Button type="submit" size="small" label="Guardar" :loading="saving" />
      </div>
    </form>
  </Dialog>
</template>
