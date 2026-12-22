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
import { reverseJournalSchema } from '../schemas/journalSchema'

const props = defineProps<{
  open: boolean
  entryNumber?: string | null
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: { reason: string; reversalDate?: string }]
}>()

const { handleSubmit, resetForm } = useForm({
  validationSchema: reverseJournalSchema,
  initialValues: {
    reason: '',
    reversalDate: '',
  },
})

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) return
    resetForm({
      values: {
        reason: '',
        reversalDate: '',
      },
    })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((form) => {
  const reversalDate = form.reversalDate?.trim()
  emit('submit', {
    reason: form.reason.trim(),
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
      data-testid="reverse-journal-dialog"
    >
      <DialogHeader standard>
        <DialogTitle> Balik Jurnal {{ entryNumber ?? '' }} </DialogTitle>
        <DialogDescription>
          Masukkan alasan pembalikan untuk membuat jurnal pembalik otomatis.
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
            label="Alasan Pembalikan"
            required
          >
            <FormControl>
              <Textarea
                v-bind="componentField"
                name="reason"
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
            data-testid="confirm-reverse-journal"
          >
            {{ submitting ? 'Membalik...' : 'Balik Jurnal' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
