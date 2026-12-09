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
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { RETURN_CONDITION_LABELS } from '@/shared/labels'
import { returnLoanSchema } from '../schemas/circulationSchemas'
import type { BookLoan, ReturnCondition, ReturnLoanInput } from '../types'

const props = defineProps<{
  open: boolean
  loan: BookLoan | null
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: { id: string; data: ReturnLoanInput }]
}>()

const { handleSubmit, values, resetForm } = useForm({
  validationSchema: returnLoanSchema,
  keepValuesOnUnmount: true,
  initialValues: {
    returnCondition: 'GOOD' as ReturnCondition,
    damageFeeRupiah: 0,
    notes: '',
  },
})

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) return
    resetForm({
      values: { returnCondition: 'GOOD', damageFeeRupiah: 0, notes: '' },
    })
  },
)

const onSubmit = handleSubmit((form) => {
  if (!props.loan) return
  const damageFee = form.damageFeeRupiah ?? 0
  emit('submit', {
    id: props.loan.id,
    data: {
      returnCondition: form.returnCondition,
      damageFeeRupiah:
        form.returnCondition === 'DAMAGED' && damageFee > 0 ? damageFee : null,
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
        <DialogTitle>Kembalikan {{ loan?.copyCode ?? '' }}</DialogTitle>
        <DialogDescription>
          Catat kondisi fisik buku dan biaya kerusakan bila buku rusak.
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
            name="returnCondition"
            label="Kondisi Kembali"
            required
          >
            <Select
              :model-value="value"
              :disabled="submitting"
              @update:model-value="handleChange"
            >
              <FormControl>
                <SelectTrigger class="w-full">
                  <SelectValue />
                </SelectTrigger>
              </FormControl>
              <SelectContent>
                <SelectItem
                  v-for="(label, key) in RETURN_CONDITION_LABELS"
                  :key="key"
                  :value="key"
                >
                  {{ label }}
                </SelectItem>
              </SelectContent>
            </Select>
          </FloatingField>

          <FloatingField
            v-if="values.returnCondition === 'DAMAGED'"
            v-slot="{ value, handleChange }"
            name="damageFeeRupiah"
            label="Biaya Kerusakan"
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
            label="Catatan"
          >
            <FormControl>
              <Textarea
                v-bind="componentField"
                rows="2"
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
            {{ submitting ? 'Memproses...' : 'Kembalikan' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
