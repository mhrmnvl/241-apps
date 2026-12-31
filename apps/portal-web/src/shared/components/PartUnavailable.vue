<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { RotateCw } from '@lucide/vue'

withDefaults(defineProps<{ subject?: string; retry: () => void }>(), {
  subject: 'Bagian ini',
})
</script>

<template>
  <div
    class="flex flex-wrap items-center gap-3 rounded-lg border border-destructive/30 bg-destructive-soft p-4"
    role="alert"
  >
    <p class="min-w-0 flex-1 basis-56 text-control wrap-break-word">
      {{ subject }} belum bisa dimuat. Coba lagi sebentar lagi.
    </p>
    <Button
      variant="outline"
      type="button"
      @click="retry()"
    >
      <RotateCw
        class="size-3.5"
        aria-hidden="true"
      />
      Coba lagi
    </Button>
  </div>
</template>
