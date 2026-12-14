<script setup lang="ts">
import { computed } from 'vue'
import { CheckCircle2 } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import type { PromotionResult } from '../types'

const props = defineProps<{
  open: boolean
  result: PromotionResult | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  done: []
}>()

const stats = computed(() => {
  if (!props.result) return []
  return [
    {
      label: 'Naik Kelas',
      value: props.result.promoted,
      color: 'text-success',
    },
    {
      label: 'Tinggal Kelas',
      value: props.result.repeated,
      color: 'text-warning',
    },
    {
      label: 'Dilewati',
      value: props.result.skipped,
      color: 'text-muted-foreground',
    },
  ]
})

function handleDone() {
  emit('done')
  emit('update:open', false)
}
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <div class="flex items-center gap-3">
          <div
            class="flex size-10 items-center justify-center rounded-full bg-success/10"
          >
            <CheckCircle2 class="size-5 text-success" />
          </div>
          <div>
            <DialogTitle>Kenaikan Kelas Berhasil</DialogTitle>
            <DialogDescription>
              Proses kenaikan kelas telah selesai.
            </DialogDescription>
          </div>
        </div>
      </DialogHeader>

      <DialogBody>
        <div class="grid grid-cols-2 gap-4 py-2">
          <div
            v-for="stat in stats"
            :key="stat.label"
            class="rounded-lg border p-4 text-center"
          >
            <p
              class="text-2xl font-semibold"
              :class="stat.color"
            >
              {{ stat.value }}
            </p>
            <p class="mt-1 text-sm text-muted-foreground">{{ stat.label }}</p>
          </div>
        </div>
      </DialogBody>

      <DialogFooter standard>
        <Button
          type="button"
          @click="handleDone"
        >
          Selesai
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
