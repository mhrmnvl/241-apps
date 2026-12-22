<script setup lang="ts">
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { watch } from 'vue'
import { DatePicker } from '@mts241alikhlash/ui'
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
import { voidReasonSchema } from '../schemas/voidSchema'

const props = defineProps<{
  open: boolean
  title: string
  confirmLabel?: string
  documentNumber?: string | null
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: { voidReason: string; reversalDate?: string }]
}>()

const { handleSubmit, resetForm } = useForm({
  validationSchema: voidReasonSchema,
  initialValues: {
    voidReason: '',
    reversalDate: '',
  },
})

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) return
    resetForm({
      values: {
        voidReason: '',
        reversalDate: '',
      },
    })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((form) => {
  const reversalDate = form.reversalDate?.trim()
  emit('submit', {
    voidReason: form.voidReason.trim(),
    ...(reversalDate ? { reversalDate } : {}),
  })
})
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent
      size="md"
      data-testid="void-reason-dialog"
    >
      <DialogHeader standard>
        <DialogTitle>
          {{ title }}{{ documentNumber ? ` (${documentNumber})` : '' }}
        </DialogTitle>
        <DialogDescription>
          Masukkan alasan pembatalan untuk membuat jurnal pembalik otomatis.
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
            name="voidReason"
            label="Alasan Pembatalan"
            required
          >
            <FormControl>
              <Textarea
                v-bind="componentField"
                name="voidReason"
                rows="3"
                :disabled="submitting"
              />
            </FormControl>
          </FloatingField>

          <FloatingField
            v-slot="{ value, handleChange }"
            name="reversalDate"
            label="Tanggal Pembalikan (Opsional)"
            always-float
          >
            <FormControl>
              <DatePicker
                :model-value="typeof value === 'string' ? value : ''"
                :placeholder="todayWib()"
                allow-future-dates
                :disabled="submitting"
                @update:model-value="handleChange"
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
            data-testid="confirm-void-button"
          >
            {{
              submitting
                ? 'Membatalkan...'
                : (confirmLabel ?? 'Batalkan Transaksi')
            }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
