<script setup lang="ts">
import { useId } from 'vue'
import { FormattedNumberInput } from '@mts241alikhlash/ui'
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
import type { ExamRoom } from '../types'

defineProps<{
  target: ExamRoom | null
  minutes: number | null
  reason: string
  extending: boolean
  error: string | null
}>()

const emit = defineEmits<{
  close: []
  'update:minutes': [value: number | null]
  'update:reason': [value: string]
  submit: []
}>()

const fieldId = useId()
</script>

<template>
  <Dialog
    :open="target !== null"
    @update:open="(value: boolean) => !value && emit('close')"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Tambah Waktu Ruangan</DialogTitle>
        <DialogDescription>
          {{ target?.code }} · {{ target?.name }}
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
          label="Tambahan menit"
          :for="`${fieldId}-minutes`"
          floating
        >
          <FormattedNumberInput
            :id="`${fieldId}-minutes`"
            :model-value="minutes"
            numeric
            suffix=" menit"
            :max-digits="3"
            @update:model-value="emit('update:minutes', $event)"
          />
        </FloatingLabelField>
        <FloatingLabelField
          label="Alasan"
          :for="`${fieldId}-extend-reason`"
          floating
        >
          <Textarea
            :id="`${fieldId}-extend-reason`"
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
          :disabled="
            extending ||
            minutes === null ||
            minutes < 1 ||
            minutes > 120 ||
            reason.trim().length < 5
          "
          @click="emit('submit')"
        >
          Tambah Waktu
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
