<script setup lang="ts">
import { watch } from 'vue'
import { useForm } from '@mts241alikhlash/ui/form'
import { FormattedNumberInput } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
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
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { markLostSchema } from '../schemas/circulationSchemas'
import type { BookLoan, MarkLostInput } from '../types'

const props = defineProps<{
  open: boolean
  loan: BookLoan | null
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: { id: string; data: MarkLostInput }]
}>()

const { handleSubmit, resetForm } = useForm({
  validationSchema: markLostSchema,
  initialValues: {
    replacementAmountRupiah: 0,
    notes: '',
  },
})

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) return
    resetForm({ values: { replacementAmountRupiah: 0, notes: '' } })
  },
)

const onSubmit = handleSubmit((form) => {
  if (!props.loan) return
  emit('submit', {
    id: props.loan.id,
    data: {
      replacementAmountRupiah:
        form.replacementAmountRupiah > 0 ? form.replacementAmountRupiah : null,
      notes: form.notes.trim() || null,
    },
  })
})
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Tandai Hilang {{ loan?.copyCode ?? '' }}</DialogTitle>
        <DialogDescription>
          Eksemplar akan berstatus dihapusbukukan dan denda penggantian dapat
          dicatat.
        </DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="onSubmit"
      >
        <DialogBody class="space-y-3">
          <Alert
            v-if="errorMessage"
            variant="destructive"
            role="alert"
          >
            <AlertDescription>{{ errorMessage }}</AlertDescription>
          </Alert>

          <FloatingField
            v-slot="{ value, handleChange }"
            name="replacementAmountRupiah"
            label="Biaya Ganti Rugi"
            always-float
          >
            <FormControl>
              <FormattedNumberInput
                :model-value="value"
                numeric
                thousands
                prefix="Rp"
                :disabled="submitting"
                @update:model-value="handleChange"
              />
            </FormControl>
          </FloatingField>

          <FloatingField
            v-slot="{ componentField }"
            name="notes"
            label="Keterangan"
          >
            <FormControl>
              <Textarea
                v-bind="componentField"
                rows="3"
                :disabled="submitting"
              />
            </FormControl>
          </FloatingField>
        </DialogBody>

        <DialogFooter
          standard
          class="justify-between"
        >
          <Button
            type="button"
            variant="outline"
            :disabled="submitting"
            @click="emit('update:open', false)"
          >
            Batal
          </Button>
          <Button
            type="submit"
            variant="destructive"
            :disabled="submitting"
          >
            {{ submitting ? 'Memproses...' : 'Tandai Hilang' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
