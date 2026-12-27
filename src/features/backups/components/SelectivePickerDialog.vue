<script setup lang="ts">
import { computed, ref, watch } from "vue";
import Button from "primevue/button";
import Dialog from "primevue/dialog";
import InputText from "primevue/inputtext";
import Tabs from "primevue/tabs";
import TabList from "primevue/tablist";
import Tab from "primevue/tab";
import TabPanels from "primevue/tabpanels";
import TabPanel from "primevue/tabpanel";
import {
  CheckSquare,
  Code2,
  Film,
  Link2,
  Loader2,
  NotebookPen,
  Search,
  ShieldCheck,
  Square,
} from "@lucide/vue";

import type { SelectableItemSummary, SelectableItemsResponse } from "@/types/backup";
import { bundleListSelectableItems, isTauriRuntime } from "@/api";
import { useUiStore } from "@/stores/useUiStore";

type PickerTab = "tech" | "media" | "links" | "notes" | "vault";

const props = defineProps<{
  visible: boolean;
  techIds: string[];
  mediaIds: string[];
  linkIds: string[];
  noteIds: string[];
  vaultIds: string[];
}>();

const emit = defineEmits<{
  "update:visible": [val: boolean];
  apply: [
    payload: {
      techIds: string[];
      mediaIds: string[];
      linkIds: string[];
      noteIds: string[];
      vaultIds: string[];
    },
  ];
}>();

const ui = useUiStore();
const loading = ref(false);
const activeTab = ref<PickerTab>("tech");
const search = ref("");
const data = ref<SelectableItemsResponse>({
  tech: [],
  media: [],
  links: [],
  notes: [],
  vault: [],
});

const localTech = ref<Set<string>>(new Set());
const localMedia = ref<Set<string>>(new Set());
const localLinks = ref<Set<string>>(new Set());
const localNotes = ref<Set<string>>(new Set());
const localVault = ref<Set<string>>(new Set());

const visibleTabs = computed<PickerTab[]>(() =>
  ui.vaultVisible
    ? ["tech", "media", "links", "notes", "vault"]
    : ["tech", "media", "links", "notes"],
);

watch(
  () => props.visible,
  async (open) => {
    if (!open) return;
    localTech.value = new Set(props.techIds);
    localMedia.value = new Set(props.mediaIds);
    localLinks.value = new Set(props.linkIds);
    localNotes.value = new Set(props.noteIds);
    localVault.value = new Set(ui.vaultVisible ? props.vaultIds : []);
    search.value = "";
    if (!ui.vaultVisible && activeTab.value === "vault") activeTab.value = "tech";

    if (!isTauriRuntime()) return;
    loading.value = true;
    try {
      const res = await bundleListSelectableItems(ui.vaultVisible);
      data.value = {
        tech: res.tech,
        media: res.media,
        links: res.links ?? [],
        notes: res.notes ?? [],
        vault: res.vault,
      };
    } finally {
      loading.value = false;
    }
  },
);

function filterItems(list: SelectableItemSummary[]): SelectableItemSummary[] {
  const q = search.value.trim().toLowerCase();
  if (!q) return list;
  return list.filter(
    (item) =>
      item.title.toLowerCase().includes(q) ||
      item.context_path.toLowerCase().includes(q) ||
      item.tags.some((t) => t.toLowerCase().includes(q)),
  );
}

const filteredByMod = computed<Record<PickerTab, SelectableItemSummary[]>>(() => ({
  tech: filterItems(data.value.tech),
  media: filterItems(data.value.media),
  links: filterItems(data.value.links ?? []),
  notes: filterItems(data.value.notes ?? []),
  vault: filterItems(data.value.vault),
}));

const totalSelected = computed(
  () =>
    localTech.value.size +
    localMedia.value.size +
    localLinks.value.size +
    localNotes.value.size +
    localVault.value.size,
);

function getSetRef(mod: PickerTab) {
  if (mod === "tech") return localTech;
  if (mod === "media") return localMedia;
  if (mod === "links") return localLinks;
  if (mod === "notes") return localNotes;
  return localVault;
}

function toggleId(mod: PickerTab, id: string) {
  const refSet = getSetRef(mod);
  const next = new Set(refSet.value);
  if (next.has(id)) next.delete(id);
  else next.add(id);
  refSet.value = next;
}

function selectFiltered() {
  const refSet = getSetRef(activeTab.value);
  const next = new Set(refSet.value);
  for (const item of filteredByMod.value[activeTab.value]) next.add(item.id);
  refSet.value = next;
}

function clearCurrentTab() {
  getSetRef(activeTab.value).value = new Set();
}

function handleApply() {
  emit("apply", {
    techIds: Array.from(localTech.value),
    mediaIds: Array.from(localMedia.value),
    linkIds: Array.from(localLinks.value),
    noteIds: Array.from(localNotes.value),
    vaultIds: ui.vaultVisible ? Array.from(localVault.value) : [],
  });
  emit("update:visible", false);
}
</script>

<template>
  <Dialog
    :visible="visible"
    modal
    header="Selección personalizada para .dsbundle"
    class="w-full max-w-2xl"
    @update:visible="(val: boolean) => emit('update:visible', val)"
  >
    <div class="flex flex-col gap-3">
      <div class="flex flex-wrap items-center gap-2">
        <div class="relative flex-1">
          <Search class="pointer-events-none absolute top-1/2 left-2.5 h-3.5 w-3.5 -translate-y-1/2 text-surface-400" />
          <InputText
            v-model="search"
            size="small"
            placeholder="Filtrar por título, ruta o tag..."
            class="w-full !pl-8 !text-xs"
          />
        </div>
        <Button size="small" severity="secondary" outlined label="Seleccionar filtrados" @click="selectFiltered" />
        <Button size="small" severity="secondary" text label="Limpiar" @click="clearCurrentTab" />
      </div>

      <Tabs v-model:value="activeTab">
        <TabList>
          <Tab value="tech">
            <span class="flex items-center gap-1.5 text-xs">
              <Code2 class="h-3.5 w-3.5" />
              Tech ({{ localTech.size }}/{{ data.tech.length }})
            </span>
          </Tab>
          <Tab value="media">
            <span class="flex items-center gap-1.5 text-xs">
              <Film class="h-3.5 w-3.5" />
              Media ({{ localMedia.size }}/{{ data.media.length }})
            </span>
          </Tab>
          <Tab value="links">
            <span class="flex items-center gap-1.5 text-xs">
              <Link2 class="h-3.5 w-3.5" />
              Recursos ({{ localLinks.size }}/{{ (data.links ?? []).length }})
            </span>
          </Tab>
          <Tab value="notes">
            <span class="flex items-center gap-1.5 text-xs">
              <NotebookPen class="h-3.5 w-3.5" />
              Notas ({{ localNotes.size }}/{{ (data.notes ?? []).length }})
            </span>
          </Tab>
          <Tab v-if="ui.vaultVisible" value="vault">
            <span class="flex items-center gap-1.5 text-xs">
              <ShieldCheck class="h-3.5 w-3.5" />
              Vault ({{ localVault.size }}/{{ data.vault.length }})
            </span>
          </Tab>
        </TabList>

        <TabPanels class="!bg-transparent !px-0 !pt-2">
          <div v-if="loading" class="flex items-center justify-center gap-2 py-10 text-xs text-surface-500">
            <Loader2 class="h-4 w-4 animate-spin" />
            Cargando elementos...
          </div>

          <template v-else>
            <TabPanel v-for="mod in visibleTabs" :key="mod" :value="mod">
              <div class="max-h-72 divide-y divide-surface-200 overflow-y-auto rounded-lg border border-surface-200 dark:divide-surface-800 dark:border-surface-800">
                <p
                  v-if="filteredByMod[mod].length === 0"
                  class="py-8 text-center text-xs text-surface-400"
                >
                  Sin elementos para mostrar.
                </p>
                <button
                  v-for="item in filteredByMod[mod]"
                  :key="item.id"
                  type="button"
                  class="flex w-full cursor-pointer items-center gap-2.5 px-3 py-2 text-left text-xs transition-colors hover:bg-surface-50 dark:hover:bg-surface-800/60"
                  @click="toggleId(mod, item.id)"
                >
                  <CheckSquare
                    v-if="getSetRef(mod).value.has(item.id)"
                    class="h-4 w-4 shrink-0 text-primary-500"
                  />
                  <Square v-else class="h-4 w-4 shrink-0 text-surface-400" />
                  <div class="min-w-0 flex-1">
                    <p class="truncate font-medium text-surface-900 dark:text-surface-100">{{ item.title }}</p>
                    <p class="truncate text-[11px] text-surface-500 dark:text-surface-400">
                      {{ item.context_path }}
                      <span v-if="item.tags.length > 0"> · {{ item.tags.slice(0, 3).join(", ") }}</span>
                    </p>
                  </div>
                </button>
              </div>
            </TabPanel>
          </template>
        </TabPanels>
      </Tabs>
    </div>

    <template #footer>
      <div class="flex w-full items-center justify-between gap-2 pt-2">
        <span class="text-xs text-surface-500 dark:text-surface-400">
          Total seleccionado: <strong>{{ totalSelected }}</strong> ficha(s)
        </span>
        <div class="flex items-center gap-2">
          <Button size="small" severity="secondary" text label="Cancelar" @click="emit('update:visible', false)" />
          <Button size="small" label="Aplicar selección" @click="handleApply" />
        </div>
      </div>
    </template>
  </Dialog>
</template>
