<script setup lang="ts">
import { ref } from "vue";
import Tabs from "primevue/tabs";
import TabList from "primevue/tablist";
import Tab from "primevue/tab";
import TabPanels from "primevue/tabpanels";
import TabPanel from "primevue/tabpanel";
import { Archive, Download, HardDrive, Upload } from "@lucide/vue";

import IncrementalBackupPanel from "@/features/backups/components/IncrementalBackupPanel.vue";
import BundleExportPanel from "@/features/backups/components/BundleExportPanel.vue";
import BundleImportPanel from "@/features/backups/components/BundleImportPanel.vue";

const activeTab = ref("incremental");
</script>

<template>
  <div class="flex w-full flex-col gap-4">
    <div class="flex items-center gap-3">
      <div
        class="flex h-10 w-10 items-center justify-center rounded-xl bg-primary-500/12 text-primary-600 dark:bg-primary-400/15 dark:text-primary-300"
      >
        <Archive class="h-5 w-5" />
      </div>
      <div>
        <h1 class="text-lg font-semibold tracking-tight">Respaldos y Exportaciones</h1>
        <p class="text-xs text-surface-500 dark:text-surface-400">
          Respaldos incrementales seguros para la nube/servidor y paquetes portátiles <code>.dsbundle</code>.
        </p>
      </div>
    </div>

    <Tabs v-model:value="activeTab">
      <TabList>
        <Tab value="incremental">
          <span class="flex items-center gap-1.5 text-xs font-medium">
            <HardDrive class="h-3.5 w-3.5" />
            Respaldo Incremental
          </span>
        </Tab>
        <Tab value="export">
          <span class="flex items-center gap-1.5 text-xs font-medium">
            <Download class="h-3.5 w-3.5" />
            Exportar .dsbundle
          </span>
        </Tab>
        <Tab value="import">
          <span class="flex items-center gap-1.5 text-xs font-medium">
            <Upload class="h-3.5 w-3.5" />
            Importar .dsbundle
          </span>
        </Tab>
      </TabList>

      <TabPanels class="!bg-transparent !px-0 !pt-4">
        <TabPanel value="incremental">
          <IncrementalBackupPanel />
        </TabPanel>
        <TabPanel value="export">
          <BundleExportPanel />
        </TabPanel>
        <TabPanel value="import">
          <BundleImportPanel />
        </TabPanel>
      </TabPanels>
    </Tabs>
  </div>
</template>
