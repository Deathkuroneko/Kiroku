<script setup lang="ts">
import { onMounted, ref, watch } from "vue";
import { useToast } from "primevue/usetoast";
import Button from "primevue/button";
import {
  Code2,
  Film,
  LayoutDashboard,
  Link2,
  Loader2,
  NotebookPen,
  RefreshCw,
  ShieldCheck,
  Tags,
} from "@lucide/vue";

import type { RecentActivityItemDto, SystemOverviewDto } from "@/types/system";
import { getSystemOverview, isTauriRuntime } from "@/api";
import { useUiStore } from "@/stores/useUiStore";
import { useSearchStore } from "@/stores/useSearchStore";
import StorageAndBackupCard from "@/features/system/components/StorageAndBackupCard.vue";
import RecentActivityCard from "@/features/system/components/RecentActivityCard.vue";
import QuickFavoritesCard from "@/features/system/components/QuickFavoritesCard.vue";

const ui = useUiStore();
const searchStore = useSearchStore();
const toast = useToast();

const overview = ref<SystemOverviewDto | null>(null);
const loading = ref(false);

async function loadOverview() {
  if (!isTauriRuntime()) return;
  loading.value = true;
  try {
    overview.value = await getSystemOverview(ui.vaultVisible);
    ui.backupHealth = overview.value.backup_health;
  } catch (err) {
    toast.add({
      severity: "error",
      summary: "Error cargando resumen",
      detail: err instanceof Error ? err.message : String(err),
      life: 4000,
    });
  } finally {
    loading.value = false;
  }
}

function handleOpenRecent(item: RecentActivityItemDto) {
  if (item.module === "vault" && !ui.vaultVisible) return;
  searchStore.selectedEntity = { module: item.module, entityId: item.entity_id };
  ui.setActiveSection(item.module);
}

function handleOpenFavorite(snippetId: string) {
  searchStore.selectedEntity = { module: "tech", entityId: snippetId };
  ui.setActiveSection("tech");
}

watch(
  () => ui.vaultVisible,
  () => {
    void loadOverview();
  },
);

onMounted(() => {
  void loadOverview();
});
</script>

<template>
  <div class="flex w-full flex-col gap-4">
    <!-- Header -->
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div class="flex items-center gap-3">
        <div
          class="flex h-10 w-10 items-center justify-center rounded-xl bg-primary-500/12 text-primary-600 dark:bg-primary-400/15 dark:text-primary-300"
        >
          <LayoutDashboard class="h-5 w-5" />
        </div>
        <div>
          <h1 class="text-lg font-semibold tracking-tight">Resumen del sistema</h1>
          <p class="text-xs text-surface-500 dark:text-surface-400">
            Estado de tu biblioteca local, almacenamiento AVIF, actividad reciente y salud de respaldos.
          </p>
        </div>
      </div>

      <Button
        size="small"
        severity="secondary"
        outlined
        label="Actualizar"
        :loading="loading"
        @click="loadOverview"
      >
        <template #icon>
          <RefreshCw class="h-3.5 w-3.5 shrink-0" />
        </template>
      </Button>
    </div>

    <div
      v-if="loading && !overview"
      class="flex items-center justify-center gap-2 rounded-xl border border-surface-200 bg-surface-0 py-16 text-sm text-surface-500 dark:border-surface-800 dark:bg-surface-900"
    >
      <Loader2 class="h-4 w-4 animate-spin" />
      Calculando métricas del sistema...
    </div>

    <template v-else-if="overview">
      <!-- Top Metric Cards -->
      <div
        :class="[
          'grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3',
          ui.vaultVisible && overview.vault_counts ? 'xl:grid-cols-6' : 'xl:grid-cols-5',
        ]"
      >
        <button
          type="button"
          class="flex cursor-pointer flex-col gap-1 rounded-xl border border-surface-200 bg-surface-0 p-4 text-left transition-colors hover:border-sky-500/50 dark:border-surface-800 dark:bg-surface-900"
          @click="ui.setActiveSection('tech')"
        >
          <span class="flex items-center gap-1.5 text-xs font-medium text-sky-600 dark:text-sky-400">
            <Code2 class="h-4 w-4" />
            Tech
          </span>
          <p class="text-2xl font-bold text-surface-900 dark:text-surface-100">
            {{ overview.tech_counts.active }}
          </p>
          <p class="text-[11px] text-surface-500 dark:text-surface-400">
            activos · {{ overview.tech_counts.trash }} en papelera
          </p>
        </button>

        <button
          type="button"
          class="flex cursor-pointer flex-col gap-1 rounded-xl border border-surface-200 bg-surface-0 p-4 text-left transition-colors hover:border-violet-500/50 dark:border-surface-800 dark:bg-surface-900"
          @click="ui.setActiveSection('media')"
        >
          <span class="flex items-center gap-1.5 text-xs font-medium text-violet-600 dark:text-violet-400">
            <Film class="h-4 w-4" />
            Media
          </span>
          <p class="text-2xl font-bold text-surface-900 dark:text-surface-100">
            {{ overview.media_counts.active }}
          </p>
          <p class="text-[11px] text-surface-500 dark:text-surface-400">
            activas · {{ overview.media_counts.trash }} en papelera
          </p>
        </button>

        <button
          type="button"
          class="flex cursor-pointer flex-col gap-1 rounded-xl border border-surface-200 bg-surface-0 p-4 text-left transition-colors hover:border-emerald-500/50 dark:border-surface-800 dark:bg-surface-900"
          @click="ui.setActiveSection('links')"
        >
          <span class="flex items-center gap-1.5 text-xs font-medium text-emerald-600 dark:text-emerald-400">
            <Link2 class="h-4 w-4" />
            Recursos
          </span>
          <p class="text-2xl font-bold text-surface-900 dark:text-surface-100">
            {{ overview.links_counts.active }}
          </p>
          <p class="text-[11px] text-surface-500 dark:text-surface-400">
            activos · {{ overview.links_counts.trash }} en papelera
          </p>
        </button>

        <button
          type="button"
          class="flex cursor-pointer flex-col gap-1 rounded-xl border border-surface-200 bg-surface-0 p-4 text-left transition-colors hover:border-cyan-500/50 dark:border-surface-800 dark:bg-surface-900"
          @click="ui.setActiveSection('notes')"
        >
          <span class="flex items-center gap-1.5 text-xs font-medium text-cyan-600 dark:text-cyan-400">
            <NotebookPen class="h-4 w-4" />
            Notas
          </span>
          <p class="text-2xl font-bold text-surface-900 dark:text-surface-100">
            {{ overview.notes_counts.active }}
          </p>
          <p class="text-[11px] text-surface-500 dark:text-surface-400">
            activas · {{ overview.notes_counts.trash }} en papelera
          </p>
        </button>

        <button
          v-if="ui.vaultVisible && overview.vault_counts"
          type="button"
          class="flex cursor-pointer flex-col gap-1 rounded-xl border border-surface-200 bg-surface-0 p-4 text-left transition-colors hover:border-emerald-500/50 dark:border-surface-800 dark:bg-surface-900"
          @click="ui.setActiveSection('vault')"
        >
          <span class="flex items-center gap-1.5 text-xs font-medium text-emerald-600 dark:text-emerald-400">
            <ShieldCheck class="h-4 w-4" />
            Vault
          </span>
          <p class="text-2xl font-bold text-surface-900 dark:text-surface-100">
            {{ overview.vault_counts.active }}
          </p>
          <p class="text-[11px] text-surface-500 dark:text-surface-400">
            activos · {{ overview.vault_counts.trash }} en papelera
          </p>
        </button>

        <button
          type="button"
          class="flex cursor-pointer flex-col gap-1 rounded-xl border border-surface-200 bg-surface-0 p-4 text-left transition-colors hover:border-primary-500/50 dark:border-surface-800 dark:bg-surface-900"
          @click="ui.setActiveSection('settings')"
        >
          <span class="flex items-center gap-1.5 text-xs font-medium text-primary-600 dark:text-primary-400">
            <Tags class="h-4 w-4" />
            Global
          </span>
          <p class="text-2xl font-bold text-surface-900 dark:text-surface-100">
            {{ overview.total_tags }}
          </p>
          <p class="text-[11px] text-surface-500 dark:text-surface-400">
            tags globales · {{ overview.total_storage_roots }} raíz(ces)
          </p>
        </button>
      </div>

      <!-- Main 2-Column Workspace -->
      <div class="grid grid-cols-1 gap-4 lg:grid-cols-2">
        <RecentActivityCard
          :items="overview.recent_items"
          @open-item="handleOpenRecent"
        />

        <div class="flex flex-col gap-4">
          <StorageAndBackupCard
            :db-bytes="overview.db_bytes"
            :total-attachments-bytes="overview.total_attachments_bytes"
            :total-attachments-files="overview.total_attachments_files"
            :storage-buckets="overview.storage_buckets"
            :backup-health="overview.backup_health"
            @refresh="loadOverview"
          />
          <QuickFavoritesCard
            :favorites="overview.tech_favorites"
            @open-snippet="handleOpenFavorite"
          />
        </div>
      </div>
    </template>
  </div>
</template>
