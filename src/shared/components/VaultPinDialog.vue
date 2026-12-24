<script setup lang="ts">
import { nextTick, ref, watch } from "vue";
import Button from "primevue/button";
import Dialog from "primevue/dialog";
import InputText from "primevue/inputtext";
import { Lock, LockOpen } from "@lucide/vue";

import { privacyVerifyPin } from "@/api";
import { useUiStore } from "@/stores/useUiStore";

const ui = useUiStore();

const pin = ref("");
const errorMsg = ref("");
const verifying = ref(false);
const inputWrapRef = ref<HTMLElement | null>(null);

watch(
  () => ui.pinPromptOpen,
  async (open) => {
    if (open) {
      pin.value = "";
      errorMsg.value = "";
      await nextTick();
      inputWrapRef.value?.querySelector("input")?.focus();
    }
  },
);

async function handleUnlock() {
  const candidate = pin.value.trim();
  if (!candidate) {
    errorMsg.value = "Introduce tu PIN para continuar.";
    return;
  }

  verifying.value = true;
  errorMsg.value = "";
  try {
    const ok = await privacyVerifyPin(candidate);
    if (ok) {
      ui.unlockVault();
    } else {
      errorMsg.value = "PIN incorrecto. Inténtalo de nuevo.";
      pin.value = "";
      await nextTick();
      inputWrapRef.value?.querySelector("input")?.focus();
    }
  } catch (err) {
    errorMsg.value = err instanceof Error ? err.message : String(err);
  } finally {
    verifying.value = false;
  }
}
</script>

<template>
  <Dialog
    v-model:visible="ui.pinPromptOpen"
    modal
    header="Desbloquear Vault"
    class="w-full max-w-xs"
  >
    <form class="flex flex-col gap-3" @submit.prevent="handleUnlock">
      <div class="flex items-center gap-2 text-xs text-surface-600 dark:text-surface-300">
        <Lock class="h-4 w-4 shrink-0 text-amber-500" />
        <span>Introduce el PIN de privacidad para mostrar Vault.</span>
      </div>

      <div ref="inputWrapRef" class="flex flex-col gap-1">
        <InputText
          v-model="pin"
          type="password"
          inputmode="numeric"
          autocomplete="off"
          maxlength="8"
          size="small"
          placeholder="PIN (4–8 dígitos)"
          class="w-full text-center font-mono tracking-widest"
          autofocus
        />
        <p v-if="errorMsg" class="text-xs font-medium text-rose-600 dark:text-rose-400">
          {{ errorMsg }}
        </p>
      </div>

      <div class="flex justify-end gap-2 pt-1">
        <Button
          type="button"
          size="small"
          severity="secondary"
          text
          label="Cancelar"
          @click="ui.pinPromptOpen = false"
        />
        <Button
          type="submit"
          size="small"
          label="Desbloquear"
          :loading="verifying"
        >
          <template #icon>
            <LockOpen class="h-3.5 w-3.5 shrink-0" />
          </template>
        </Button>
      </div>
    </form>
  </Dialog>
</template>
