<script setup lang="ts">
import { ArrowLeft } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'

defineProps<{
  wroteIt: boolean
  busy: boolean
  canDecide: boolean
}>()

const emit = defineEmits<{
  back: []
  returnPackage: []
  approve: []
}>()
</script>

<template>
  <div
    class="mt-2 flex min-h-[var(--control-h-lg,2.25rem)] shrink-0 flex-wrap items-center justify-between gap-2 rounded-lg border border-border bg-card/85 px-3 py-1 shadow-xs backdrop-blur-md"
  >
    <Button
      variant="ghost"
      @click="emit('back')"
    >
      <ArrowLeft class="size-4" />
      Kembali
    </Button>
    <div class="flex flex-wrap items-center gap-2">
      <Button
        type="button"
        variant="outline"
        :disabled="busy || !canDecide"
        @click="emit('returnPackage')"
      >
        Kembalikan
      </Button>
      <Button
        v-if="!wroteIt"
        type="button"
        :disabled="busy || !canDecide"
        @click="emit('approve')"
      >
        Setujui
      </Button>
    </div>
  </div>
</template>
