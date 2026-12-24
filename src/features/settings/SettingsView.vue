<script setup lang="ts">
import { ref } from "vue";
import Tabs from "primevue/tabs";
import TabList from "primevue/tablist";
import Tab from "primevue/tab";
import TabPanels from "primevue/tabpanels";
import TabPanel from "primevue/tabpanel";
import { HardDrive, Import, Palette, Settings, Tags } from "@lucide/vue";

import TagsManager from "@/features/settings/components/TagsManager.vue";
import StorageRootsManager from "@/features/settings/components/StorageRootsManager.vue";
import LegacyImportPanel from "@/features/settings/components/LegacyImportPanel.vue";
import AppearanceAndPrivacyPanel from "@/features/settings/components/AppearanceAndPrivacyPanel.vue";

const activeTab = ref("tags");
</script>

<template>
  <div class="flex w-full flex-col gap-4">
    <div class="flex items-center gap-3">
      <div
        class="flex h-10 w-10 items-center justify-center rounded-xl bg-primary-500/12 text-primary-600 dark:bg-primary-400/15 dark:text-primary-300"
      >
        <Settings class="h-5 w-5" />
      </div>
      <div>
        <h1 class="text-lg font-semibold tracking-tight">Configuración y Herramientas Core</h1>
        <p class="text-xs text-surface-500 dark:text-surface-400">
          Gestiona tags multilingües, raíces de almacenamiento, importación v1 y privacidad.
        </p>
      </div>
    </div>

    <Tabs v-model:value="activeTab">
      <TabList>
        <Tab value="tags">
          <span class="flex items-center gap-1.5 text-xs font-medium">
            <Tags class="h-3.5 w-3.5" />
            Tags globales
          </span>
        </Tab>
        <Tab value="roots">
          <span class="flex items-center gap-1.5 text-xs font-medium">
            <HardDrive class="h-3.5 w-3.5" />
            Raíces de almacenamiento
          </span>
        </Tab>
        <Tab value="import">
          <span class="flex items-center gap-1.5 text-xs font-medium">
            <Import class="h-3.5 w-3.5" />
            Importar v1
          </span>
        </Tab>
        <Tab value="appearance">
          <span class="flex items-center gap-1.5 text-xs font-medium">
            <Palette class="h-3.5 w-3.5" />
            Apariencia y Privacidad
          </span>
        </Tab>
      </TabList>

      <TabPanels class="!bg-transparent !px-0 !pt-4">
        <TabPanel value="tags">
          <TagsManager />
        </TabPanel>
        <TabPanel value="roots">
          <StorageRootsManager />
        </TabPanel>
        <TabPanel value="import">
          <LegacyImportPanel />
        </TabPanel>
        <TabPanel value="appearance">
          <AppearanceAndPrivacyPanel />
        </TabPanel>
      </TabPanels>
    </Tabs>
  </div>
</template>
