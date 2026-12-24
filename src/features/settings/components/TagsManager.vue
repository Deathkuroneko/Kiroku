<script setup lang="ts">
import { computed, ref } from "vue";
import { useConfirm } from "primevue/useconfirm";
import { useToast } from "primevue/usetoast";
import Button from "primevue/button";
import InputText from "primevue/inputtext";
import { Pencil, Plus, Search, Trash2 } from "@lucide/vue";

import type { Tag } from "@/types/core";
import { useCoreStore } from "@/stores/useCoreStore";
import { TAG_COLORS } from "@/shared/constants/tagColors";
import TagBadge from "@/shared/components/TagBadge.vue";
import TagFormDialog from "@/features/settings/components/TagFormDialog.vue";

const core = useCoreStore();
const confirm = useConfirm();
const toast = useToast();

const filterText = ref("");
const colorFilter = ref<string>("all");
const dialogVisible = ref(false);
const editingTag = ref<Tag | null>(null);

const filteredTags = computed(() => {
  const q = filterText.value.trim().toLowerCase();
  return core.tags.filter((tag) => {
    if (colorFilter.value !== "all" && tag.color !== colorFilter.value) {
      return false;
    }
    if (!q) return true;
    const haystack = [
      tag.name_es,
      tag.name_en,
      tag.name_jp,
      tag.name_romaji,
      tag.aliases_text,
    ]
      .filter(Boolean)
      .join(" ")
      .toLowerCase();
    return haystack.includes(q);
  });
});

function openCreate() {
  editingTag.value = null;
  dialogVisible.value = true;
}

function openEdit(tag: Tag) {
  editingTag.value = tag;
  dialogVisible.value = true;
}

function confirmDelete(tag: Tag) {
  confirm.require({
    header: "Eliminar tag",
    message: `¿Seguro que deseas eliminar el tag "${tag.name_es}"? Se ocultará de nuevos elementos.`,
    acceptLabel: "Eliminar",
    rejectLabel: "Cancelar",
    acceptClass: "p-button-danger p-button-sm",
    rejectClass: "p-button-secondary p-button-text p-button-sm",
    accept: async () => {
      try {
        await core.deleteTag(tag.id);
        toast.add({
          severity: "success",
          summary: "Tag eliminado",
          detail: tag.name_es,
          life: 2500,
        });
      } catch (err) {
        toast.add({
          severity: "error",
          summary: "Error eliminando tag",
          detail: err instanceof Error ? err.message : String(err),
          life: 4000,
        });
      }
    },
  });
}
</script>

<template>
  <div class="flex flex-col gap-4">
    <!-- Toolbar -->
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div class="flex flex-wrap items-center gap-2">
        <div class="relative w-64">
          <Search class="pointer-events-none absolute top-1/2 left-3 h-3.5 w-3.5 -translate-y-1/2 text-surface-400" />
          <InputText
            v-model="filterText"
            size="small"
            placeholder="Filtrar tags ES/EN/JP/alias..."
            class="w-full !pl-8 !text-xs"
          />
        </div>

        <div class="flex flex-wrap items-center gap-1">
          <button
            type="button"
            :class="[
              'cursor-pointer rounded-md px-2 py-1 text-xs transition-colors',
              colorFilter === 'all'
                ? 'bg-primary-500 text-white'
                : 'bg-surface-100 text-surface-600 hover:bg-surface-200 dark:bg-surface-800 dark:text-surface-300',
            ]"
            @click="colorFilter = 'all'"
          >
            Todos ({{ core.tags.length }})
          </button>
          <button
            v-for="c in TAG_COLORS"
            :key="c.value"
            type="button"
            v-tooltip.top="c.label"
            :class="[
              'flex h-6 w-6 cursor-pointer items-center justify-center rounded-md border transition-transform',
              colorFilter === c.value
                ? 'scale-110 border-primary-500 ring-2 ring-primary-500/30'
                : 'border-surface-200 dark:border-surface-700',
            ]"
            @click="colorFilter = colorFilter === c.value ? 'all' : c.value"
          >
            <span :class="['h-3 w-3 rounded-full', c.dotClass]" />
          </button>
        </div>
      </div>

      <Button size="small" label="Nuevo tag" @click="openCreate">
        <template #icon>
          <Plus class="h-3.5 w-3.5 shrink-0" />
        </template>
      </Button>
    </div>

    <!-- Tags Table -->
    <div
      class="overflow-x-auto rounded-xl border border-surface-200 bg-surface-0 dark:border-surface-800 dark:bg-surface-900"
    >
      <table class="w-full border-collapse text-left text-xs">
        <thead>
          <tr class="border-b border-surface-200 bg-surface-50 text-[11px] font-semibold tracking-wide text-surface-500 uppercase dark:border-surface-800 dark:bg-surface-950/60 dark:text-surface-400">
            <th class="px-3.5 py-2.5">ES</th>
            <th class="px-3.5 py-2.5">EN</th>
            <th class="px-3.5 py-2.5">JP</th>
            <th class="px-3.5 py-2.5">Romaji</th>
            <th class="px-3.5 py-2.5">Alias</th>
            <th class="px-3.5 py-2.5 text-right">Acciones</th>
          </tr>
        </thead>
        <tbody class="divide-y divide-surface-100 dark:divide-surface-800">
          <tr v-if="filteredTags.length === 0">
            <td colspan="6" class="px-4 py-10 text-center text-surface-500 dark:text-surface-400">
              No hay tags que coincidan con el filtro.
            </td>
          </tr>
          <tr
            v-for="tag in filteredTags"
            :key="tag.id"
            class="transition-colors hover:bg-surface-50 dark:hover:bg-surface-800/60"
          >
            <td class="px-3.5 py-2.5">
              <TagBadge :tag="tag" size="md" show-multilingual-tooltip />
            </td>
            <td class="px-3.5 py-2.5 text-surface-700 dark:text-surface-200">
              {{ tag.name_en || "—" }}
            </td>
            <td class="px-3.5 py-2.5 text-surface-700 dark:text-surface-200">
              {{ tag.name_jp || "—" }}
            </td>
            <td class="px-3.5 py-2.5 text-surface-600 dark:text-surface-300">
              {{ tag.name_romaji || "—" }}
            </td>
            <td class="max-w-xs truncate px-3.5 py-2.5 text-surface-500 dark:text-surface-400">
              {{ tag.aliases_text || "—" }}
            </td>
            <td class="px-3.5 py-2.5 text-right">
              <div class="inline-flex items-center gap-1">
                <Button
                  text
                  rounded
                  size="small"
                  severity="secondary"
                  aria-label="Editar tag"
                  @click="openEdit(tag)"
                >
                  <template #icon>
                    <Pencil class="h-3.5 w-3.5" />
                  </template>
                </Button>
                <Button
                  text
                  rounded
                  size="small"
                  severity="danger"
                  aria-label="Eliminar tag"
                  @click="confirmDelete(tag)"
                >
                  <template #icon>
                    <Trash2 class="h-3.5 w-3.5" />
                  </template>
                </Button>
              </div>
            </td>
          </tr>
        </tbody>
      </table>
    </div>

    <TagFormDialog v-model:visible="dialogVisible" :editing-tag="editingTag" />
  </div>
</template>
