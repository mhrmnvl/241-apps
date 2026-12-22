<script setup lang="ts">
import { formatMonthYear } from '@mts241alikhlash/web-shared/utils/format'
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
import { reopenPeriodSchema } from '../schemas/periodSchema'

const props = defineProps<{
  open: boolean
  period: { year: number; month: number } | null
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: { year: number; month: number; reopenReason: string }]
}>()

const { handleSubmit, resetForm } = useForm({
  validationSchema: reopenPeriodSchema,
  initialValues: {
    reopenReason: '',
  },
})

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) return
    resetForm({ values: { reopenReason: '' } })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((form) => {
  if (!props.period) return
  emit('submit', {
    year: props.period.year,
    month: props.period.month,
    reopenReason: form.reopenReason.trim(),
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
      data-testid="reopen-period-dialog"
      @open-auto-focus.prevent
    >
      <DialogHeader standard>
        <DialogTitle>
          Buka Kembali Periode
          {{ period ? formatMonthYear(period.year, period.month) : '' }}
        </DialogTitle>
        <DialogDescription>
          Masukkan alasan pembukaan kembali periode fiskal untuk pencatatan
          audit.
        </DialogDescription>
      </DialogHeader>

      <form
        id="reopen-period-form"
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
            name="reopenReason"
            label="Alasan Buka Kembali"
            required
          >
            <FormControl>
              <Textarea
                v-bind="componentField"
                name="reopenReason"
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
            {{ submitting ? 'Memproses...' : 'Buka Kembali' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
