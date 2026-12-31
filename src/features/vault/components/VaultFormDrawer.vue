<script setup lang="ts">
import { computed } from "vue";
import Button from "primevue/button";
import Drawer from "primevue/drawer";
import InputNumber from "primevue/inputnumber";
import InputText from "primevue/inputtext";
import Select from "primevue/select";
import Textarea from "primevue/textarea";
import { AlertTriangle } from "@lucide/vue";

import type { VaultItemDto } from "@/types/vault";
import CoverUploader from "@/shared/components/CoverUploader.vue";
import DynamicPairsEditor from "@/shared/components/DynamicPairsEditor.vue";
import FormDraftBanner from "@/shared/components/FormDraftBanner.vue";
import TagFieldSelector from "@/shared/components/tags/TagFieldSelector.vue";
import VaultStorageFields from "@/features/vault/components/VaultStorageFields.vue";
import { useVaultForm } from "@/features/vault/composables/useVaultForm";
import { VAULT_STATUS_OPTIONS } from "@/features/vault/constants/vaultOptions";

const props = defineProps<{
  visible: boolean;
  editingItem: VaultItemDto | null;
}>();

const emit = defineEmits<{
  "update:visible": [value: boolean];
}>();

const isEditing = computed(() => props.editingItem !== null);

const {
  saving,
  duplicates,
  coverAttachment,
  activeUploadJobId,
  linkPairs,
  customPairs,
  form,
  storage,
  isDirty,
  draftRestored,
  hasActiveDraft,
  clearDraft,
  requestClose,
  submit,
} = useVaultForm(
  () => props.visible,
  () => props.editingItem,
  () => emit("update:visible", false),
);

const closeButtonProps = computed(() =>
  !isEditing.value && hasActiveDraft.value
    ? {
        severity: "secondary",
        text: true,
        rounded: true,
        title: "Cerrar temporalmente (el borrador se conserva)",
      }
    : undefined,
);

function handleCloseRequest() {
  requestClose(() => emit("update:visible", false));
}
</script>

<template>
  <Drawer
    :visible="visible"
    position="right"
    :dismissable="false"
    :close-on-escape="!isDirty"
    :close-button-props="closeButtonProps"
    class="!w-full max-w-2xl"
    @update:visible="(val: boolean) => { if (!val) handleCloseRequest(); }"
  >
    <template #header>
      <div class="flex min-w-0 flex-1 flex-wrap items-center gap-2 pr-2">
        <span class="text-base font-semibold text-surface-900 dark:text-surface-100">
          {{ isEditing ? "Editar registro de Vault" : "Nuevo registro en Vault" }}
        </span>
        <FormDraftBanner
          :visible="!isEditing && hasActiveDraft"
          :restored="draftRestored"
          @clear="clearDraft"
        />
      </div>
    </template>
    <form class="flex flex-col gap-4 pb-6" @submit.prevent="submit">
      <div class="flex flex-col gap-1.5">
        <label class="text-xs font-medium text-surface-600 dark:text-surface-300">
          Título principal <span class="text-rose-500">*</span>
        </label>
        <InputText v-model="form.title" size="small" placeholder="Título del archivo o juego" autofocus />

        <div
          v-if="duplicates.length > 0"
          class="rounded-lg border border-amber-500/40 bg-amber-500/12 px-3 py-2 text-xs text-amber-800 dark:text-amber-300"
        >
          <div class="mb-1 flex items-center gap-1.5 font-semibold">
            <AlertTriangle class="h-3.5 w-3.5 shrink-0" />
            Posibles duplicados encontrados ({{ duplicates.length }})
          </div>
          <ul class="list-disc pl-4">
            <li v-for="dup in duplicates" :key="dup.id">
              {{ dup.title }}<span v-if="dup.alt_title_en"> ({{ dup.alt_title_en }})</span>
            </li>
          </ul>
        </div>
      </div>

      <CoverUploader
        v-model="coverAttachment"
        v-model:active-job-id="activeUploadJobId"
        category="vault"
        label="Portada de Vault"
      />

      <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
        <div class="flex flex-col gap-1">
          <label class="text-xs font-medium text-surface-600 dark:text-surface-300">Título EN</label>
          <InputText v-model="form.alt_title_en" size="small" />
        </div>
        <div class="flex flex-col gap-1">
          <label class="text-xs font-medium text-surface-600 dark:text-surface-300">Título JP</label>
          <InputText v-model="form.alt_title_jp" size="small" />
        </div>
        <div class="flex flex-col gap-1">
          <label class="text-xs font-medium text-surface-600 dark:text-surface-300">Romaji</label>
          <InputText v-model="form.alt_title_romaji" size="small" />
        </div>
        <div class="flex flex-col gap-1">
          <label class="text-xs font-medium text-surface-600 dark:text-surface-300">Alias extra</label>
          <InputText v-model="form.aliases_text" size="small" placeholder="Separados por coma" />
        </div>
      </div>

      <div class="grid grid-cols-1 gap-3 sm:grid-cols-3">
        <div class="flex min-w-0 flex-col gap-1">
          <label class="text-xs font-medium text-surface-600 dark:text-surface-300">Estado</label>
          <Select
            v-model="form.status"
            :options="VAULT_STATUS_OPTIONS"
            option-label="label"
            option-value="value"
            size="small"
            class="w-full"
          />
        </div>
        <div class="flex min-w-0 flex-col gap-1">
          <label class="text-xs font-medium text-surface-600 dark:text-surface-300">Versión</label>
          <InputText v-model="form.version_label" size="small" placeholder="v1.4.2 / Final" class="w-full min-w-0" />
        </div>
        <div class="flex min-w-0 flex-col gap-1">
          <label class="text-xs font-medium text-surface-600 dark:text-surface-300">Puntuación (1–10)</label>
          <InputNumber
            v-model="form.rating"
            size="small"
            :min="1"
            :max="10"
            show-buttons
            fluid
            class="w-full"
            input-class="w-full min-w-0"
          />
        </div>
      </div>

      <TagFieldSelector v-model="form.tag_ids" />

      <VaultStorageFields v-model="storage" />

      <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
        <div class="flex flex-col gap-1">
          <label class="text-xs font-medium text-surface-600 dark:text-surface-300">Descripción</label>
          <Textarea v-model="form.description" rows="3" auto-resize class="!text-xs" />
        </div>
        <div class="flex flex-col gap-1">
          <label class="text-xs font-medium text-surface-600 dark:text-surface-300">Notas personales</label>
          <Textarea v-model="form.notes" rows="3" auto-resize class="!text-xs" />
        </div>
      </div>

      <DynamicPairsEditor
        v-model="linkPairs"
        title="Enlaces externos"
        first-placeholder="Etiqueta (ej. VNDB)"
        second-placeholder="https://..."
        add-label="Enlace"
      />
      <DynamicPairsEditor
        v-model="customPairs"
        title="Campos personalizados"
        first-placeholder="Clave (ej. Motor)"
        second-placeholder="Valor (ej. RPG Maker)"
        add-label="Campo"
      />
    </form>

    <template #footer>
      <div class="flex w-full justify-end gap-2 border-t border-surface-200 bg-surface-0 pt-3 dark:border-surface-800 dark:bg-surface-900">
        <Button
          v-tooltip.top="!isEditing && hasActiveDraft ? 'Cierra temporalmente el panel conservando el borrador' : undefined"
          type="button"
          size="small"
          severity="secondary"
          text
          :label="!isEditing && hasActiveDraft ? 'Ocultar (borrador)' : 'Cancelar'"
          @click="handleCloseRequest"
        />
        <Button
          type="button"
          size="small"
          :label="isEditing ? 'Guardar cambios' : 'Crear registro'"
          :loading="saving"
          @click="submit"
        />
      </div>
    </template>
  </Drawer>
</template>
