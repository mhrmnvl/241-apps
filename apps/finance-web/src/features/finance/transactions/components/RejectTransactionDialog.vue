<script setup lang="ts">
import { watch } from 'vue'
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
import { FloatingField, FormControl, useForm } from '@mts241alikhlash/ui/form'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { rejectTransactionSchema } from '../schemas/transactionSchema'

const props = defineProps<{
  open: boolean
  documentNumber?: string | null
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [rejectionReason: string]
}>()

const { handleSubmit, resetForm } = useForm({
  validationSchema: rejectTransactionSchema,
  initialValues: {
    rejectionReason: '',
  },
})

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) return
    resetForm({ values: { rejectionReason: '' } })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((form) => {
  emit('submit', form.rejectionReason.trim())
})
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent
      size="md"
      data-testid="reject-transaction-dialog"
    >
      <DialogHeader standard>
        <DialogTitle>Tolak Pengajuan {{ documentNumber ?? '' }}</DialogTitle>
        <DialogDescription>
          Masukkan alasan penolakan agar pembuat pengajuan dapat memperbaikinya.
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
            name="rejectionReason"
            label="Alasan Penolakan"
            required
          >
            <FormControl>
              <Textarea
                v-bind="componentField"
                name="rejectionReason"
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
            data-testid="confirm-reject-button"
          >
            {{ submitting ? 'Menolak...' : 'Tolak Pengajuan' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
