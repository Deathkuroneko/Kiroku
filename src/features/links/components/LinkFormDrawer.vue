<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { useDebounceFn } from "@vueuse/core";
import { useToast } from "primevue/usetoast";
import Button from "primevue/button";
import Checkbox from "primevue/checkbox";
import Drawer from "primevue/drawer";
import InputText from "primevue/inputtext";
import MultiSelect from "primevue/multiselect";
import Select from "primevue/select";
import Textarea from "primevue/textarea";
import { AlertTriangle, Eye, Plus, Save } from "@lucide/vue";

import type { Tag } from "@/types/core";
import type { LinkDuplicateMatchDto, LinkItemDto } from "@/types/links";
import { isTauriRuntime, linksCheckDuplicateUrl } from "@/api";
import { useCoreStore } from "@/stores/useCoreStore";
import { useLinksStore } from "@/stores/useLinksStore";
import TagFormDialog from "@/features/settings/components/TagFormDialog.vue";

const CUSTOM_KIND_VALUE = "__custom__";

const props = defineProps<{
  visible: boolean;
  editingItem: LinkItemDto | null;
}>();

const emit = defineEmits<{
  "update:visible": [val: boolean];
  viewExisting: [match: LinkDuplicateMatchDto];
}>();

const core = useCoreStore();
const links = useLinksStore();
const toast = useToast();

const url = ref("");
const title = ref("");
const folderId = ref<string | null>(null);
const selectedKind = ref("Herramienta");
const customKind = ref("");
const notes = ref("");
const tagIds = ref<string[]>([]);
const isFavorite = ref(false);

const duplicates = ref<LinkDuplicateMatchDto[]>([]);
const saving = ref(false);
const tagDialogOpen = ref(false);
let dupSeq = 0;

async function handleTagCreated(createdTag: Tag) {
  await core.loadCoreData();
  if (!tagIds.value.includes(createdTag.id)) {
    tagIds.value = [...tagIds.value, createdTag.id];
  }
}

const folderOptions = computed(() => [
  { id: null as string | null, name: "Sin carpeta" },
  ...links.folders.map((f) => ({ id: f.id as string | null, name: f.name })),
]);

const kindOptions = computed(() => [
  ...links.kinds.map((k) => ({ label: k, value: k })),
  { label: "Otro (nuevo tipo)...", value: CUSTOM_KIND_VALUE },
]);

const tagOptions = computed(() =>
  core.tags.map((t) => ({
    id: t.id,
    label: t.name_en ? `${t.name_es} (${t.name_en})` : t.name_es,
  })),
);

const checkDuplicatesDebounced = useDebounceFn(async (rawUrl: string) => {
  const trimmed = rawUrl.trim();
  if (!trimmed || !isTauriRuntime()) {
    duplicates.value = [];
    return;
  }
  const seq = ++dupSeq;
  try {
    const matches = await linksCheckDuplicateUrl(trimmed, props.editingItem?.id ?? null);
    if (seq === dupSeq) {
      duplicates.value = matches;
    }
  } catch {
    if (seq === dupSeq) {
      duplicates.value = [];
    }
  }
}, 300);

watch(url, (val) => {
  if (!props.visible) return;
  void checkDuplicatesDebounced(val);
});

watch(
  () => props.visible,
  (open) => {
    if (!open) return;
    duplicates.value = [];
    dupSeq++;
    const item = props.editingItem;
    if (item) {
      url.value = item.url;
      title.value = item.title;
      folderId.value = item.folder_id;
      if (links.kinds.includes(item.kind)) {
        selectedKind.value = item.kind;
        customKind.value = "";
      } else {
        selectedKind.value = CUSTOM_KIND_VALUE;
        customKind.value = item.kind;
      }
      notes.value = item.notes;
      tagIds.value = item.tags.map((t) => t.id);
      isFavorite.value = item.is_favorite;
    } else {
      url.value = "";
      title.value = "";
      folderId.value = links.uncategorizedOnly ? null : links.selectedFolderId;
      selectedKind.value = links.selectedKind ?? "Herramienta";
      customKind.value = "";
      notes.value = "";
      tagIds.value = links.selectedTagId ? [links.selectedTagId] : [];
      isFavorite.value = false;
    }
  },
);

function handleKeydown(event: KeyboardEvent) {
  if ((event.ctrlKey || event.metaKey) && event.key === "Enter") {
    event.preventDefault();
    void handleSubmit();
  }
}

async function handleSubmit() {
  const trimmedUrl = url.value.trim();
  const trimmedTitle = title.value.trim();
  if (!trimmedUrl) {
    toast.add({
      severity: "warn",
      summary: "URL requerida",
      detail: "Ingresa la dirección del recurso.",
      life: 2500,
    });
    return;
  }
  if (!trimmedTitle) {
    toast.add({
      severity: "warn",
      summary: "Título requerido",
      detail: "Escribe un título descriptivo para el recurso.",
      life: 2500,
    });
    return;
  }

  const finalKind =
    selectedKind.value === CUSTOM_KIND_VALUE
      ? customKind.value.trim() || "Herramienta"
      : selectedKind.value;

  saving.value = true;
  try {
    await links.saveLink({
      id: props.editingItem?.id ?? null,
      folder_id: folderId.value,
      title: trimmedTitle,
      url: trimmedUrl,
      notes: notes.value.trim(),
      kind: finalKind,
      is_favorite: isFavorite.value,
      tag_ids: tagIds.value,
    });
    toast.add({
      severity: "success",
      summary: props.editingItem ? "Recurso actualizado" : "Recurso guardado",
      detail: trimmedTitle,
      life: 2500,
    });
    emit("update:visible", false);
  } catch (err) {
    toast.add({
      severity: "error",
      summary: "No se pudo guardar",
      detail: err instanceof Error ? err.message : String(err),
      life: 4000,
    });
  } finally {
    saving.value = false;
  }
}
</script>

<template>
  <Drawer
    :visible="visible"
    position="right"
    :header="editingItem ? 'Editar recurso' : 'Nuevo recurso'"
    class="!w-full max-w-xl"
    @update:visible="(val: boolean) => emit('update:visible', val)"
  >
    <form class="flex flex-col gap-3.5" @submit.prevent="handleSubmit" @keydown="handleKeydown">
      <!-- URL + Live Duplicate Detection -->
      <div class="flex flex-col gap-1.5">
        <label class="text-xs font-medium text-surface-700 dark:text-surface-200">
          URL *
        </label>
        <InputText
          v-model="url"
          size="small"
          autofocus
          placeholder="https://github.com/... o dominio directo"
          class="w-full font-mono !text-xs"
        />

        <!-- Duplicate Alert Card (non-blocking) -->
        <div
          v-if="duplicates.length > 0"
          class="flex flex-col gap-2 rounded-xl border border-amber-500/40 bg-amber-500/10 p-3 text-xs text-amber-900 dark:border-amber-400/35 dark:bg-amber-500/12 dark:text-amber-200"
        >
          <div class="flex items-center gap-1.5 font-semibold">
            <AlertTriangle class="h-4 w-4 shrink-0 text-amber-500" />
            Esta URL ya está guardada ({{ duplicates.length }})
          </div>

          <div
            v-for="dup in duplicates"
            :key="dup.id"
            class="flex flex-wrap items-center justify-between gap-2 rounded-lg border border-amber-500/25 bg-surface-0/80 px-2.5 py-1.5 dark:bg-surface-900/70"
          >
            <div class="min-w-0 flex-1">
              <p class="truncate font-semibold text-surface-900 dark:text-surface-100">
                {{ dup.title }}
              </p>
              <p class="truncate text-[11px] text-surface-500 dark:text-surface-400">
                {{ dup.folder_name || "Sin carpeta" }} · {{ dup.kind }}
                <span
                  v-if="dup.is_in_trash"
                  class="ml-1 rounded-full bg-rose-500/15 px-1.5 py-0.5 text-[10px] font-semibold text-rose-700 dark:text-rose-300"
                >
                  En papelera
                </span>
              </p>
            </div>

            <Button
              type="button"
              size="small"
              severity="warn"
              outlined
              label="Ver existente"
              @click="emit('viewExisting', dup)"
            >
              <template #icon>
                <Eye class="h-3.5 w-3.5 shrink-0" />
              </template>
            </Button>
          </div>
        </div>
      </div>

      <!-- Title -->
      <div class="flex flex-col gap-1.5">
        <label class="text-xs font-medium text-surface-700 dark:text-surface-200">
          Título *
        </label>
        <InputText
          v-model="title"
          size="small"
          placeholder="Nombre claro del recurso o herramienta"
          class="w-full"
        />
      </div>

      <!-- Folder + Kind -->
      <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
        <div class="flex flex-col gap-1.5">
          <label class="text-xs font-medium text-surface-700 dark:text-surface-200">
            Carpeta
          </label>
          <Select
            v-model="folderId"
            :options="folderOptions"
            option-label="name"
            option-value="id"
            size="small"
            class="w-full"
          />
        </div>

        <div class="flex flex-col gap-1.5">
          <label class="text-xs font-medium text-surface-700 dark:text-surface-200">
            Tipo
          </label>
          <Select
            v-model="selectedKind"
            :options="kindOptions"
            option-label="label"
            option-value="value"
            size="small"
            class="w-full"
          />
        </div>
      </div>

      <!-- Custom Kind Input -->
      <div v-if="selectedKind === CUSTOM_KIND_VALUE" class="flex flex-col gap-1.5">
        <label class="text-xs font-medium text-surface-700 dark:text-surface-200">
          Nombre del nuevo tipo personalizado
        </label>
        <InputText
          v-model="customKind"
          size="small"
          placeholder="Ej: Prompts, Dataset, Plantilla, Podcast..."
          class="w-full"
        />
      </div>

      <!-- Quick Note -->
      <div class="flex flex-col gap-1.5">
        <label class="text-xs font-medium text-surface-700 dark:text-surface-200">
          Nota rápida
        </label>
        <Textarea
          v-model="notes"
          rows="3"
          auto-resize
          placeholder="Para qué sirve, credenciales públicas, versión recomendada..."
          class="w-full !text-xs"
        />
      </div>

      <!-- Global Tags -->
      <div class="flex flex-col gap-1.5">
        <div class="flex items-center justify-between gap-2">
          <label class="text-xs font-medium text-surface-700 dark:text-surface-200">
            Tags globales
          </label>
          <Button
            type="button"
            size="small"
            severity="secondary"
            outlined
            label="Nuevo tag"
            @click="tagDialogOpen = true"
          >
            <template #icon>
              <Plus class="h-3.5 w-3.5 shrink-0" />
            </template>
          </Button>
        </div>
        <MultiSelect
          v-model="tagIds"
          :options="tagOptions"
          option-label="label"
          option-value="id"
          filter
          display="chip"
          placeholder="Selecciona tags..."
          empty-message="No hay tags creados"
          empty-filter-message="Sin coincidencias"
          class="w-full !text-xs"
        />
      </div>

      <!-- Favorite -->
      <label class="flex cursor-pointer items-center gap-2 pt-1 text-xs font-medium text-surface-700 dark:text-surface-200">
        <Checkbox v-model="isFavorite" binary input-id="link-favorite-checkbox" />
        <span>Marcar como favorito</span>
      </label>

      <!-- Footer Buttons -->
      <div class="mt-2 flex items-center justify-between gap-2 border-t border-surface-200 pt-3 dark:border-surface-800">
        <span class="text-[11px] text-surface-400">
          Atajo: <kbd class="rounded border border-surface-300 px-1 py-0.5 font-mono text-[10px] dark:border-surface-700">Ctrl+Enter</kbd>
        </span>

        <div class="flex items-center gap-2">
          <Button
            type="button"
            size="small"
            severity="secondary"
            text
            label="Cancelar"
            @click="emit('update:visible', false)"
          />
          <Button
            type="submit"
            size="small"
            :label="editingItem ? 'Guardar cambios' : 'Guardar recurso'"
            :loading="saving"
          >
            <template #icon>
              <Save class="h-3.5 w-3.5 shrink-0" />
            </template>
          </Button>
        </div>
      </div>
    </form>

    <TagFormDialog
      v-model:visible="tagDialogOpen"
      :editing-tag="null"
      @saved="handleTagCreated"
    />
  </Drawer>
</template>
