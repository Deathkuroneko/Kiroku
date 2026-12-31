<script setup lang="ts">
import {
  computed,
  defineAsyncComponent,
  onMounted,
  onUnmounted,
  type Component,
} from "vue";
import { useToast } from "primevue/usetoast";
import { isTauriRuntime, runAutoBackupIfDue } from "@/api";
import { useUiStore, type AppSection } from "@/stores/useUiStore";
import AppShell from "@/shared/AppShell.vue";
import SearchResultsView from "@/shared/components/SearchResultsView.vue";
import TechView from "@/features/tech/TechView.vue";
import MediaView from "@/features/media/MediaView.vue";
import VaultView from "@/features/vault/VaultView.vue";

const LinksView = defineAsyncComponent(
  () => import("@/features/links/LinksView.vue"),
);
const NotesView = defineAsyncComponent(
  () => import("@/features/notes/NotesView.vue"),
);
const SystemOverviewView = defineAsyncComponent(
  () => import("@/features/system/SystemOverviewView.vue"),
);
const BackupsView = defineAsyncComponent(
  () => import("@/features/backups/BackupsView.vue"),
);
const SettingsView = defineAsyncComponent(
  () => import("@/features/settings/SettingsView.vue"),
);

const ui = useUiStore();
const toast = useToast();

const viewMap: Record<AppSection, Component> = {
  tech: TechView,
  media: MediaView,
  links: LinksView,
  notes: NotesView,
  vault: VaultView,
  overview: SystemOverviewView,
  backups: BackupsView,
  settings: SettingsView,
  search: SearchResultsView,
};

const activeComponent = computed(() => viewMap[ui.activeSection]);

let autoBackupRanThisSession = false;
let autoBackupTimer: ReturnType<typeof setTimeout> | null = null;

onMounted(() => {
  if (!isTauriRuntime() || autoBackupRanThisSession) return;
  autoBackupTimer = window.setTimeout(async () => {
    if (autoBackupRanThisSession) return;
    autoBackupRanThisSession = true;
    try {
      const result = await runAutoBackupIfDue();
      if (result.status === "executed") {
        void ui.refreshBackupHealth();
        const copied = result.report?.attachments_copied ?? 0;
        toast.add({
          severity: "success",
          summary: "Respaldo automático completado",
          detail:
            copied > 0
              ? `Snapshot actualizado · ${copied} adjunto(s) AVIF nuevos.`
              : "Snapshot SQLite actualizado correctamente.",
          life: 3800,
        });
      } else if (result.status === "target_unavailable") {
        void ui.refreshBackupHealth();
      }
    } catch {
      // Never block or interrupt startup on silent auto-backup check
    }
  }, 3800);
});

onUnmounted(() => {
  if (autoBackupTimer !== null) {
    window.clearTimeout(autoBackupTimer);
    autoBackupTimer = null;
  }
});
</script>

<template>
  <AppShell>
    <component :is="activeComponent" />
  </AppShell>
</template>
