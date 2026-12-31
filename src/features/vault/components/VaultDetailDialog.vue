<script setup lang="ts">
import { computed } from "vue";
import { useToast } from "primevue/usetoast";
import Button from "primevue/button";
import Dialog from "primevue/dialog";
import {
  ExternalLink as ExternalLinkIcon,
  Pencil,
  Star,
  Trash2,
} from "@lucide/vue";

import type { Tag } from "@/types/core";
import type { VaultItemDto } from "@/types/vault";
import { openExternalUrl } from "@/api";
import { useCoreStore } from "@/stores/useCoreStore";
import { useAssetUrl } from "@/shared/composables/useAssetUrl";
import TagBadge from "@/shared/components/TagBadge.vue";
import VaultCoverPlaceholder from "@/features/vault/components/VaultCoverPlaceholder.vue";
import VaultFilePanel from "@/features/vault/components/VaultFilePanel.vue";
import { getStatusMeta } from "@/features/vault/constants/vaultOptions";

const props = defineProps<{
  visible: boolean;
  item: VaultItemDto | null;
  isMissingLocal: boolean;
}>();

const emit = defineEmits<{
  "update:visible": [value: boolean];
  edit: [item: VaultItemDto];
  trash: [item: VaultItemDto];
  previewCover: [src: string, caption: string];
  tagClick: [tagId: string];
}>();

const core = useCoreStore();
const toast = useToast();
const { resolveAssetUrl } = useAssetUrl();

const thumbUrl = computed(() => resolveAssetUrl(props.item?.cover_thumb_path));
const fullCoverUrl = computed(
  () => resolveAssetUrl(props.item?.cover_path) ?? thumbUrl.value,
);
const statusMeta = computed(() =>
  props.item ? getStatusMeta(props.item.status) : null,
);
const resolvedTags = computed<Tag[]>(() =>
  (props.item?.tag_ids ?? [])
    .map((id) => core.tagMap.get(id))
    .filter((t): t is Tag => t !== undefined),
);

async function handleOpenLink(url: string) {
  try {
    await openExternalUrl(url);
  } catch (err) {
    toast.add({
      severity: "error",
      summary: "No se pudo abrir el enlace",
      detail: err instanceof Error ? err.message : String(err),
      life: 3500,
    });
  }
}

function handleTagClick(tagId: string) {
  emit("tagClick", tagId);
  emit("update:visible", false);
}
</script>

<template>
  <Dialog
    :visible="visible"
    modal
    dismissable-mask
    :header="item?.title || 'Detalle de Vault'"
    class="w-full max-w-4xl"
    @update:visible="(val: boolean) => emit('update:visible', val)"
  >
    <div
      v-if="item"
      class="grid grid-cols-1 gap-5 md:grid-cols-[300px_1fr] lg:grid-cols-[340px_1fr]"
    >
      <!-- Left Column: Adaptive Uncropped Cover + Quick Actions -->
      <div class="flex flex-col gap-3">
        <div
          class="flex min-h-[200px] max-h-[380px] w-full items-center justify-center overflow-hidden rounded-xl border border-surface-200 bg-surface-100 p-2 dark:border-surface-800 dark:bg-surface-950/80"
        >
          <img
            v-if="thumbUrl"
            :src="thumbUrl"
            :alt="item.title"
            class="mx-auto max-h-[364px] max-w-full cursor-zoom-in rounded-lg object-contain"
            @click="fullCoverUrl && emit('previewCover', fullCoverUrl, item.title)"
          />
          <VaultCoverPlaceholder
            v-else
            :file-ext="item.file_ext"
            :file-name="item.file_name"
            :execution-type="item.execution_type"
            size="lg"
          />
        </div>

        <div class="flex flex-wrap items-center justify-center gap-2">
          <span
            v-if="statusMeta"
            :class="['rounded-full border px-2.5 py-0.5 text-xs font-medium', statusMeta.badgeClass]"
          >
            {{ statusMeta.label }}
          </span>
          <span
            v-if="item.version_label"
            class="rounded border border-surface-300 bg-surface-100 px-2 py-0.5 font-mono text-xs dark:border-surface-700 dark:bg-surface-800"
          >
            {{ item.version_label }}
          </span>
          <span
            v-if="item.rating"
            class="inline-flex items-center gap-1 rounded-full border border-amber-500/30 bg-amber-500/10 px-2.5 py-0.5 text-xs font-semibold text-amber-600 dark:text-amber-300"
          >
            <Star class="h-3.5 w-3.5 fill-amber-400 text-amber-400" />
            {{ item.rating }} / 10
          </span>
        </div>

        <div class="flex flex-col gap-1.5">
          <Button
            size="small"
            label="Editar"
            @click="emit('update:visible', false); emit('edit', item)"
          >
            <template #icon>
              <Pencil class="h-3.5 w-3.5 shrink-0" />
            </template>
          </Button>
          <Button
            size="small"
            severity="danger"
            outlined
            label="Mover a papelera"
            @click="emit('update:visible', false); emit('trash', item)"
          >
            <template #icon>
              <Trash2 class="h-3.5 w-3.5 shrink-0" />
            </template>
          </Button>
        </div>
      </div>

      <!-- Right Column: Metadata, File Panel, Links, Custom Fields, Tags -->
      <div class="flex min-w-0 flex-col gap-3.5 text-xs">
        <div
          v-if="item.alt_title_en || item.alt_title_jp || item.alt_title_romaji || item.aliases_text"
          class="grid grid-cols-1 gap-1.5 rounded-xl border border-surface-200 bg-surface-50 p-3 sm:grid-cols-2 dark:border-surface-800 dark:bg-surface-950/60"
        >
          <div v-if="item.alt_title_en">
            <span class="text-surface-400">EN:</span>
            <span class="ml-1.5 font-medium">{{ item.alt_title_en }}</span>
          </div>
          <div v-if="item.alt_title_jp">
            <span class="text-surface-400">JP:</span>
            <span class="ml-1.5 font-medium">{{ item.alt_title_jp }}</span>
          </div>
          <div v-if="item.alt_title_romaji">
            <span class="text-surface-400">Romaji:</span>
            <span class="ml-1.5 font-medium">{{ item.alt_title_romaji }}</span>
          </div>
          <div v-if="item.aliases_text">
            <span class="text-surface-400">Alias:</span>
            <span class="ml-1.5 text-surface-600 dark:text-surface-300">{{ item.aliases_text }}</span>
          </div>
        </div>

        <div v-if="item.description" class="space-y-1">
          <p class="text-[11px] font-semibold uppercase tracking-wide text-surface-400">Descripción</p>
          <p class="whitespace-pre-line text-surface-700 dark:text-surface-200">{{ item.description }}</p>
        </div>

        <div v-if="item.notes" class="space-y-1">
          <p class="text-[11px] font-semibold uppercase tracking-wide text-surface-400">Notas personales</p>
          <p class="whitespace-pre-line text-surface-600 dark:text-surface-300">{{ item.notes }}</p>
        </div>

        <VaultFilePanel :item="item" :is-missing-local="isMissingLocal" />

        <div v-if="item.links.length > 0" class="space-y-1.5">
          <p class="text-[11px] font-semibold uppercase tracking-wide text-surface-400">Enlaces</p>
          <div class="flex flex-wrap gap-2">
            <button
              v-for="(lnk, idx) in item.links"
              :key="idx"
              type="button"
              class="inline-flex cursor-pointer items-center gap-1.5 rounded-lg border border-primary-500/30 bg-primary-500/10 px-2.5 py-1 text-xs font-medium text-primary-600 transition-colors hover:bg-primary-500/20 dark:text-primary-300"
              @click="handleOpenLink(lnk.url)"
            >
              <ExternalLinkIcon class="h-3 w-3" />
              {{ lnk.label || lnk.url }}
            </button>
          </div>
        </div>

        <div v-if="item.custom_fields.length > 0" class="space-y-1.5">
          <p class="text-[11px] font-semibold uppercase tracking-wide text-surface-400">
            Campos personalizados
          </p>
          <div class="grid grid-cols-1 gap-2 sm:grid-cols-2">
            <div
              v-for="(cf, idx) in item.custom_fields"
              :key="idx"
              class="rounded-lg border border-surface-200 bg-surface-50 px-3 py-2 dark:border-surface-800 dark:bg-surface-950/60"
            >
              <p class="text-[10px] font-medium uppercase text-surface-400">{{ cf.key }}</p>
              <p class="mt-0.5 break-words text-xs text-surface-800 dark:text-surface-100">{{ cf.value }}</p>
            </div>
          </div>
        </div>

        <div v-if="resolvedTags.length > 0" class="space-y-1.5">
          <p class="text-[11px] font-semibold uppercase tracking-wide text-surface-400">
            Tags (clic para filtrar)
          </p>
          <div class="flex flex-wrap gap-1.5">
            <button
              v-for="tag in resolvedTags"
              :key="tag.id"
              type="button"
              class="cursor-pointer transition-transform hover:scale-105"
              @click="handleTagClick(tag.id)"
            >
              <TagBadge :tag="tag" size="md" show-multilingual-tooltip />
            </button>
          </div>
        </div>
      </div>
    </div>
  </Dialog>
</template>
