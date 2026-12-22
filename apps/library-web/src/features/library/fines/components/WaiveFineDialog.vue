<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { watch } from 'vue'
import { useForm } from '@mts241alikhlash/ui/form'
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
import { waiveFineSchema } from '../schemas/waiveFineSchema'
import type { LoanFine, WaiveFineInput } from '../types'

const props = defineProps<{
  open: boolean
  fine: LoanFine | null
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: { id: string; data: WaiveFineInput }]
}>()

const { handleSubmit, resetForm } = useForm({
  validationSchema: waiveFineSchema,
  initialValues: { reason: '' },
})

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) return
    resetForm({ values: { reason: '' } })
  },
)

const onSubmit = handleSubmit((form) => {
  if (!props.fine) return
  emit('submit', { id: props.fine.id, data: { reason: form.reason.trim() } })
})
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>
          Bebaskan Denda {{ fine ? formatRupiah(fine.amountRupiah) : '' }}
        </DialogTitle>
        <DialogDescription>
          Cantumkan alasan pembebasan atau dispensasi denda perpustakaan.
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
            v-slot="{ componentField }"
            name="reason"
            label="Alasan Pembebasan"
            required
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
            :disabled="submitting"
          >
            {{ submitting ? 'Memproses...' : 'Bebaskan' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
