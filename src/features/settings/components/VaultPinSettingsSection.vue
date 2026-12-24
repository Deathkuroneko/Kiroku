<script setup lang="ts">
import { ref } from "vue";
import { useToast } from "primevue/usetoast";
import Button from "primevue/button";
import Dialog from "primevue/dialog";
import InputText from "primevue/inputtext";
import { KeyRound, Lock, ShieldOff } from "@lucide/vue";

import { isTauriRuntime, privacyRemovePin, privacySetPin } from "@/api";
import { useUiStore } from "@/stores/useUiStore";

const ui = useUiStore();
const toast = useToast();

const dialogMode = ref<"set" | "remove" | null>(null);
const currentPin = ref("");
const newPin = ref("");
const confirmPin = ref("");
const errorMsg = ref("");
const saving = ref(false);

function openSetDialog() {
  dialogMode.value = "set";
  currentPin.value = "";
  newPin.value = "";
  confirmPin.value = "";
  errorMsg.value = "";
}

function openRemoveDialog() {
  dialogMode.value = "remove";
  currentPin.value = "";
  errorMsg.value = "";
}

function closeDialog() {
  dialogMode.value = null;
  errorMsg.value = "";
}

async function handleSubmit() {
  if (!isTauriRuntime()) {
    toast.add({
      severity: "warn",
      summary: "Entorno Tauri requerido",
      detail: "Solo disponible dentro de la ventana nativa de Kiroku.",
      life: 3000,
    });
    return;
  }

  errorMsg.value = "";

  if (dialogMode.value === "set") {
    if (ui.hasVaultPin && !currentPin.value.trim()) {
      errorMsg.value = "Introduce tu PIN actual.";
      return;
    }
    if (!/^\d{4,8}$/.test(newPin.value)) {
      errorMsg.value = "El nuevo PIN debe tener entre 4 y 8 dígitos numéricos.";
      return;
    }
    if (newPin.value !== confirmPin.value) {
      errorMsg.value = "La confirmación del PIN no coincide.";
      return;
    }

    saving.value = true;
    try {
      await privacySetPin(ui.hasVaultPin ? currentPin.value : null, newPin.value);
      await ui.refreshPinStatus();
      toast.add({
        severity: "success",
        summary: ui.hasVaultPin ? "PIN de Vault guardado" : "PIN configurado",
        detail: "Al iniciar Kiroku, Vault permanecerá oculto hasta ingresar tu PIN.",
        life: 3500,
      });
      closeDialog();
    } catch (err) {
      errorMsg.value = err instanceof Error ? err.message : String(err);
    } finally {
      saving.value = false;
    }
    return;
  }

  if (dialogMode.value === "remove") {
    if (!currentPin.value.trim()) {
      errorMsg.value = "Introduce el PIN actual para desactivarlo.";
      return;
    }
    saving.value = true;
    try {
      await privacyRemovePin(currentPin.value);
      await ui.refreshPinStatus();
      toast.add({
        severity: "info",
        summary: "PIN eliminado",
        detail: "Vault ya no solicitará PIN para mostrarse.",
        life: 3000,
      });
      closeDialog();
    } catch (err) {
      errorMsg.value = err instanceof Error ? err.message : String(err);
    } finally {
      saving.value = false;
    }
  }
}
</script>

<template>
  <div class="flex flex-wrap items-center justify-between gap-3 border-t border-surface-200 pt-3.5 dark:border-surface-800">
    <div class="min-w-0 flex-1">
      <div class="flex items-center gap-2">
        <Lock class="h-3.5 w-3.5 text-surface-500" />
        <span class="text-xs font-semibold text-surface-800 dark:text-surface-100">
          PIN opcional para desbloquear Vault
        </span>
        <span
          :class="[
            'rounded-full px-2 py-0.5 text-[10px] font-semibold',
            ui.hasVaultPin
              ? 'bg-emerald-500/15 text-emerald-700 dark:text-emerald-300'
              : 'bg-surface-200/80 text-surface-500 dark:bg-surface-800 dark:text-surface-400',
          ]"
        >
          {{ ui.hasVaultPin ? "Activo" : "Sin PIN" }}
        </span>
      </div>
      <p class="mt-0.5 text-xs text-surface-500 dark:text-surface-400">
        Si está activo, Kiroku inicia con Vault oculto y solicita el PIN al desbloquear (ocultar sigue siendo instantáneo).
      </p>
    </div>

    <div class="flex flex-wrap items-center gap-2">
      <Button
        size="small"
        severity="secondary"
        outlined
        :label="ui.hasVaultPin ? 'Cambiar PIN' : 'Configurar PIN'"
        @click="openSetDialog"
      >
        <template #icon>
          <KeyRound class="h-3.5 w-3.5 shrink-0" />
        </template>
      </Button>

      <Button
        v-if="ui.hasVaultPin"
        size="small"
        severity="danger"
        outlined
        label="Quitar PIN"
        @click="openRemoveDialog"
      >
        <template #icon>
          <ShieldOff class="h-3.5 w-3.5 shrink-0" />
        </template>
      </Button>
    </div>

    <Dialog
      :visible="dialogMode !== null"
      modal
      :header="
        dialogMode === 'remove'
          ? 'Quitar PIN de Vault'
          : ui.hasVaultPin
            ? 'Cambiar PIN de Vault'
            : 'Configurar PIN de Vault'
      "
      class="w-full max-w-xs"
      @update:visible="(v: boolean) => { if (!v) closeDialog(); }"
    >
      <form class="flex flex-col gap-3" @submit.prevent="handleSubmit">
        <div v-if="ui.hasVaultPin" class="flex flex-col gap-1">
          <label class="text-xs font-medium text-surface-600 dark:text-surface-300">PIN actual</label>
          <InputText
            v-model="currentPin"
            type="password"
            inputmode="numeric"
            maxlength="8"
            size="small"
            placeholder="PIN actual"
            autofocus
          />
        </div>

        <template v-if="dialogMode === 'set'">
          <div class="flex flex-col gap-1">
            <label class="text-xs font-medium text-surface-600 dark:text-surface-300">
              Nuevo PIN (4–8 dígitos)
            </label>
            <InputText
              v-model="newPin"
              type="password"
              inputmode="numeric"
              maxlength="8"
              size="small"
              placeholder="Ej. 1234"
              :autofocus="!ui.hasVaultPin"
            />
          </div>

          <div class="flex flex-col gap-1">
            <label class="text-xs font-medium text-surface-600 dark:text-surface-300">
              Confirmar nuevo PIN
            </label>
            <InputText
              v-model="confirmPin"
              type="password"
              inputmode="numeric"
              maxlength="8"
              size="small"
              placeholder="Repite el PIN"
            />
          </div>
        </template>

        <p v-if="errorMsg" class="text-xs font-medium text-rose-600 dark:text-rose-400">
          {{ errorMsg }}
        </p>

        <div class="flex justify-end gap-2 pt-1">
          <Button type="button" size="small" severity="secondary" text label="Cancelar" @click="closeDialog" />
          <Button
            type="submit"
            size="small"
            :severity="dialogMode === 'remove' ? 'danger' : undefined"
            :label="dialogMode === 'remove' ? 'Quitar PIN' : 'Guardar PIN'"
            :loading="saving"
          />
        </div>
      </form>
    </Dialog>
  </div>
</template>
