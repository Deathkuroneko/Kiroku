<script setup lang="ts">
import { computed, onMounted, type Component } from "vue";
import { useEventListener } from "@vueuse/core";
import Button from "primevue/button";
import ConfirmDialog from "primevue/confirmdialog";
import Toast from "primevue/toast";
import {
  Archive,
  Code2,
  Eye,
  EyeOff,
  Film,
  HardDrive,
  LayoutDashboard,
  Link2,
  Moon,
  NotebookPen,
  PanelLeftClose,
  PanelLeftOpen,
  Settings,
  ShieldCheck,
  Sun,
} from "@lucide/vue";

import { useUiStore, type AppSection } from "@/stores/useUiStore";
import { useCoreStore } from "@/stores/useCoreStore";
import { useAssetUrl } from "@/shared/composables/useAssetUrl";
import { formatRelativeDateTime, isBackupFresh } from "@/shared/utils/formatters";
import GlobalSearchBar from "@/shared/components/GlobalSearchBar.vue";
import UploadQueueBanner from "@/shared/components/UploadQueueBanner.vue";
import VaultPinDialog from "@/shared/components/VaultPinDialog.vue";

interface NavItem {
  id: Exclude<AppSection, "search">;
  label: string;
  icon: Component;
  group: "primary" | "system";
  privateOnly?: boolean;
}

const ui = useUiStore();
const core = useCoreStore();
const { ensureBaseDir } = useAssetUrl();

const allNavItems: NavItem[] = [
  { id: "tech", label: "Tech", icon: Code2, group: "primary" },
  { id: "media", label: "Media", icon: Film, group: "primary" },
  { id: "links", label: "Recursos", icon: Link2, group: "primary" },
  { id: "notes", label: "Notas", icon: NotebookPen, group: "primary" },
  { id: "vault", label: "Vault", icon: ShieldCheck, group: "primary", privateOnly: true },
  { id: "overview", label: "Resumen", icon: LayoutDashboard, group: "system" },
  { id: "backups", label: "Respaldos", icon: Archive, group: "system" },
  { id: "settings", label: "Configuración", icon: Settings, group: "system" },
];

const primaryNav = computed(() =>
  allNavItems.filter(
    (item) => item.group === "primary" && !(item.privateOnly && !ui.vaultVisible),
  ),
);

const systemNav = computed(() => allNavItems.filter((item) => item.group === "system"));

const backupIsHealthy = computed(() =>
  isBackupFresh(ui.backupHealth?.last_backup_at, 7),
);

const backupStatusLabel = computed(() => {
  const last = ui.backupHealth?.last_backup_at;
  if (!last) return "Sin respaldo aún";
  return `Último respaldo: ${formatRelativeDateTime(last)}`;
});

useEventListener(window, "keydown", (event: KeyboardEvent) => {
  if (event.ctrlKey && event.shiftKey && event.key.toLowerCase() === "h") {
    event.preventDefault();
    ui.toggleVaultVisibility();
  }
});

onMounted(() => {
  void ensureBaseDir();
  void ui.hydrateFromSettings();
  void core.loadCoreData();
});
</script>

<template>
  <div
    class="flex h-screen w-screen overflow-hidden bg-surface-50 text-surface-900 dark:bg-surface-950 dark:text-surface-100"
  >
    <Toast position="bottom-right" />
    <ConfirmDialog />
    <UploadQueueBanner />
    <VaultPinDialog />

    <!-- Collapsible Left Sidebar -->
    <aside
      :class="[
        'flex h-full shrink-0 flex-col border-r border-surface-200 bg-surface-0 transition-[width] duration-200 dark:border-surface-800 dark:bg-surface-900',
        ui.sidebarCollapsed ? 'w-16' : 'w-60',
      ]"
    >
      <div
        class="flex h-13 shrink-0 items-center justify-between border-b border-surface-200 px-3 dark:border-surface-800"
      >
        <div
          v-if="!ui.sidebarCollapsed"
          class="flex items-center gap-2.5 overflow-hidden pl-1"
        >
          <div
            class="flex h-7 w-7 shrink-0 items-center justify-center rounded-lg bg-primary-500 text-xs font-bold tracking-tight text-white shadow-xs"
          >
            K
          </div>
          <div class="flex flex-col leading-tight">
            <span class="text-sm font-semibold tracking-tight">Kiroku</span>
            <span class="text-[10px] text-surface-500 dark:text-surface-400">
              Offline-First
            </span>
          </div>
        </div>

        <button
          type="button"
          :title="ui.sidebarCollapsed ? 'Expandir panel' : 'Colapsar panel'"
          :aria-label="ui.sidebarCollapsed ? 'Expandir panel' : 'Colapsar panel'"
          class="flex cursor-pointer items-center justify-center rounded-lg border border-surface-300 bg-surface-100 p-1.5 text-surface-700 transition-colors hover:bg-surface-200 dark:border-surface-700 dark:bg-surface-800 dark:text-surface-200 dark:hover:bg-surface-700"
          @click="ui.toggleSidebar()"
        >
          <PanelLeftOpen v-if="ui.sidebarCollapsed" :size="18" />
          <PanelLeftClose v-else :size="18" />
        </button>
      </div>

      <nav class="flex flex-1 flex-col justify-between overflow-y-auto px-2 py-3">
        <div class="flex flex-col gap-1">
          <p
            v-if="!ui.sidebarCollapsed"
            class="px-2.5 pb-1 text-[11px] font-medium tracking-wider text-surface-400 uppercase dark:text-surface-500"
          >
            Espacios
          </p>
          <button
            v-for="item in primaryNav"
            :key="item.id"
            type="button"
            v-tooltip.right="ui.sidebarCollapsed ? item.label : undefined"
            :class="[
              'flex w-full cursor-pointer items-center gap-3 rounded-lg px-2.5 py-2 text-sm font-medium transition-colors',
              ui.sidebarCollapsed ? 'justify-center' : 'justify-start',
              ui.activeSection === item.id
                ? 'bg-primary-500/12 text-primary-600 dark:bg-primary-400/15 dark:text-primary-300'
                : 'text-surface-600 hover:bg-surface-100 hover:text-surface-900 dark:text-surface-400 dark:hover:bg-surface-800 dark:hover:text-surface-100',
            ]"
            @click="ui.setActiveSection(item.id)"
          >
            <component :is="item.icon" class="h-4 w-4 shrink-0" />
            <span v-if="!ui.sidebarCollapsed" class="truncate">{{ item.label }}</span>
          </button>
        </div>

        <div class="flex flex-col gap-1">
          <!-- Passive Incremental Backup Status Indicator -->
          <button
            type="button"
            :title="backupStatusLabel"
            v-tooltip.right="ui.sidebarCollapsed ? backupStatusLabel : undefined"
            :class="[
              'mb-2 flex w-full cursor-pointer items-center rounded-lg border border-surface-200/80 bg-surface-50/80 text-surface-600 transition-colors hover:border-surface-300 hover:bg-surface-100 hover:text-surface-900 dark:border-surface-800 dark:bg-surface-950/60 dark:text-surface-400 dark:hover:border-surface-700 dark:hover:bg-surface-800/80 dark:hover:text-surface-200',
              ui.sidebarCollapsed ? 'relative justify-center p-2' : 'gap-2 px-2.5 py-1.5',
            ]"
            @click="ui.setActiveSection('backups')"
          >
            <template v-if="ui.sidebarCollapsed">
              <HardDrive class="h-4 w-4 shrink-0" />
              <span
                :class="[
                  'absolute top-1.5 right-1.5 h-2 w-2 rounded-full',
                  backupIsHealthy ? 'bg-emerald-500' : 'bg-amber-500',
                ]"
              />
            </template>
            <template v-else>
              <span
                :class="[
                  'h-2 w-2 shrink-0 rounded-full',
                  backupIsHealthy ? 'bg-emerald-500' : 'bg-amber-500',
                ]"
              />
              <span class="truncate text-[11px] font-medium">{{ backupStatusLabel }}</span>
            </template>
          </button>

          <div class="flex flex-col gap-1 border-t border-surface-200 pt-3 dark:border-surface-800">
            <p
              v-if="!ui.sidebarCollapsed"
              class="px-2.5 pb-1 text-[11px] font-medium tracking-wider text-surface-400 uppercase dark:text-surface-500"
            >
              Sistema
            </p>
            <button
              v-for="item in systemNav"
              :key="item.id"
              type="button"
              v-tooltip.right="ui.sidebarCollapsed ? item.label : undefined"
              :class="[
                'flex w-full cursor-pointer items-center gap-3 rounded-lg px-2.5 py-2 text-sm font-medium transition-colors',
                ui.sidebarCollapsed ? 'justify-center' : 'justify-start',
                ui.activeSection === item.id
                  ? 'bg-primary-500/12 text-primary-600 dark:bg-primary-400/15 dark:text-primary-300'
                  : 'text-surface-600 hover:bg-surface-100 hover:text-surface-900 dark:text-surface-400 dark:hover:bg-surface-800 dark:hover:text-surface-100',
              ]"
              @click="ui.setActiveSection(item.id)"
            >
              <component :is="item.icon" class="h-4 w-4 shrink-0" />
              <span v-if="!ui.sidebarCollapsed" class="truncate">{{ item.label }}</span>
            </button>

            <button
              type="button"
              v-tooltip.right="
                ui.sidebarCollapsed
                  ? ui.privacyMode
                    ? 'Modo Privacidad activo (Ctrl+Shift+H)'
                    : 'Activar Modo Privacidad (Ctrl+Shift+H)'
                  : undefined
              "
              :class="[
                'mt-1 flex w-full cursor-pointer items-center gap-3 rounded-lg px-2.5 py-2 text-xs font-medium transition-colors',
                ui.sidebarCollapsed ? 'justify-center' : 'justify-between',
                ui.privacyMode
                  ? 'bg-amber-500/15 text-amber-600 dark:text-amber-300'
                  : 'text-surface-500 hover:bg-surface-100 hover:text-surface-800 dark:text-surface-400 dark:hover:bg-surface-800 dark:hover:text-surface-200',
              ]"
              @click="ui.toggleVaultVisibility()"
            >
              <span class="flex items-center gap-2.5">
                <EyeOff v-if="ui.privacyMode" class="h-4 w-4 shrink-0" />
                <Eye v-else class="h-4 w-4 shrink-0" />
                <span v-if="!ui.sidebarCollapsed">
                  {{ ui.privacyMode ? "Privacidad ON" : "Privacidad OFF" }}
                </span>
              </span>
              <kbd
                v-if="!ui.sidebarCollapsed"
                class="rounded border border-surface-300 px-1.5 py-0.5 font-mono text-[10px] text-surface-500 dark:border-surface-700 dark:text-surface-400"
              >
                Ctrl+⇧+H
              </kbd>
            </button>
          </div>
        </div>
      </nav>
    </aside>

    <!-- Main Column -->
    <div class="flex min-w-0 flex-1 flex-col overflow-hidden">
      <header
        class="flex h-13 shrink-0 items-center justify-between gap-3 border-b border-surface-200 bg-surface-0 px-4 dark:border-surface-800 dark:bg-surface-900"
      >
        <GlobalSearchBar />

        <div class="flex shrink-0 items-center gap-1.5">
          <Button
            text
            rounded
            size="small"
            severity="secondary"
            :aria-label="ui.isDark ? 'Cambiar a tema claro' : 'Cambiar a tema oscuro'"
            v-tooltip.bottom="ui.isDark ? 'Cambiar a tema claro' : 'Cambiar a tema oscuro'"
            @click="ui.toggleTheme()"
          >
            <template #icon>
              <Sun v-if="ui.isDark" class="h-4 w-4 text-amber-400" />
              <Moon v-else class="h-4 w-4 text-slate-600" />
            </template>
          </Button>
        </div>
      </header>

      <main class="min-h-0 flex-1 overflow-y-auto p-5">
        <slot />
      </main>
    </div>
  </div>
</template>
