<script setup lang="ts">
import { useEventListener } from "@vueuse/core";
import Button from "primevue/button";
import { X } from "@lucide/vue";

const props = withDefaults(
  defineProps<{
    visible: boolean;
    src: string | null;
    alt?: string;
    caption?: string;
  }>(),
  {
    alt: "Vista ampliada",
    caption: "",
  },
);

const emit = defineEmits<{
  "update:visible": [value: boolean];
}>();

function close() {
  emit("update:visible", false);
}

useEventListener(
  window,
  "keydown",
  (event: KeyboardEvent) => {
    if (props.visible && event.key === "Escape") {
      event.preventDefault();
      event.stopImmediatePropagation();
      close();
    }
  },
  { capture: true },
);
</script>

<template>
  <Teleport to="body">
    <Transition
      enter-active-class="transition-opacity duration-150"
      enter-from-class="opacity-0"
      leave-active-class="transition-opacity duration-150"
      leave-to-class="opacity-0"
    >
      <div
        v-if="visible && src"
        class="fixed inset-0 z-[9999] flex flex-col items-center justify-center bg-black/85 p-6 backdrop-blur-xs"
        @click.self="close"
      >
        <Button
          rounded
          severity="secondary"
          aria-label="Cerrar visor"
          class="!fixed top-4 right-4 z-10 !bg-surface-900/80 !text-white hover:!bg-surface-800"
          @click="close"
        >
          <template #icon>
            <X class="h-4 w-4" />
          </template>
        </Button>

        <img
          :src="src"
          :alt="alt"
          class="max-h-[90vh] max-w-[90vw] rounded-lg object-contain shadow-2xl"
        />

        <p
          v-if="caption"
          class="mt-3 max-w-2xl truncate rounded-full bg-black/60 px-3.5 py-1 text-xs text-surface-200"
        >
          {{ caption }}
        </p>
      </div>
    </Transition>
  </Teleport>
</template>
