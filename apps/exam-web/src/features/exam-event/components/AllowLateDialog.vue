<script setup lang="ts">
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
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import type { SeatedStudent } from '../services/examEventService'

defineProps<{
  target: SeatedStudent | null
  reason: string
  saving: boolean
  error: string | null
}>()

const emit = defineEmits<{
  close: []
  'update:reason': [value: string]
  submit: []
}>()
</script>

<template>
  <Dialog
    :open="target !== null"
    @update:open="(value: boolean) => !value && emit('close')"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Izinkan Masuk Terlambat</DialogTitle>
        <DialogDescription>
          {{ target?.name ?? 'Siswa' }} · {{ target?.classroomName ?? '-' }}
        </DialogDescription>
      </DialogHeader>
      <DialogBody class="space-y-4">
        <div
          v-if="error"
          class="rounded-md border border-destructive/40 bg-destructive/5 p-3 text-control"
          role="alert"
        >
          {{ error }}
        </div>
        <FloatingLabelField
          label="Alasan"
          :for="'seat-flag-reason'"
          floating
        >
          <Textarea
            id="seat-flag-reason"
            :model-value="reason"
            maxlength="300"
            rows="3"
            @update:model-value="emit('update:reason', String($event ?? ''))"
          />
        </FloatingLabelField>
      </DialogBody>
      <DialogFooter standard>
        <Button
          type="button"
          variant="outline"
          @click="emit('close')"
        >
          Batal
        </Button>
        <Button
          type="button"
          :disabled="saving || reason.trim().length < 5"
          @click="emit('submit')"
        >
          Izinkan
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
