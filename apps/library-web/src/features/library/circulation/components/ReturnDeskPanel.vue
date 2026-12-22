<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { useForm } from '@mts241alikhlash/ui/form'
import { FormattedNumberInput } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { FINE_REASON_LABELS, RETURN_CONDITION_LABELS } from '@/shared/labels'
import { returnByCodeSchema } from '../schemas/circulationSchemas'
import type {
  LoanSettlement,
  ReturnByCodeInput,
  ReturnCondition,
} from '../types'

defineProps<{
  submitting?: boolean
  errorMessage?: string | null
  lastSettlement: LoanSettlement | null
}>()

const emit = defineEmits<{
  submit: [payload: ReturnByCodeInput]
}>()

const { handleSubmit, values, resetForm } = useForm({
  validationSchema: returnByCodeSchema,
  keepValuesOnUnmount: true,
  initialValues: {
    copyCode: '',
    returnCondition: 'GOOD' as ReturnCondition,
    damageFeeRupiah: 0,
    notes: '',
  },
})

const onSubmit = handleSubmit((form) => {
  const damageFee = form.damageFeeRupiah ?? 0
  emit('submit', {
    copyCode: form.copyCode.trim(),
    returnCondition: form.returnCondition,
    damageFeeRupiah:
      form.returnCondition === 'DAMAGED' && damageFee > 0 ? damageFee : null,
    notes: form.notes.trim() || null,
  })
})

defineExpose({
  clearAfterSuccess: () => {
    resetForm({
      values: {
        copyCode: '',
        returnCondition: 'GOOD',
        damageFeeRupiah: 0,
        notes: '',
      },
    })
  },
})
</script>

<template>
  <Card
    gap="none"
    class="shadow-none"
  >
    <CardHeader standard>
      <CardTitle size="md">Pengembalian Cepat via Kode Eksemplar</CardTitle>
    </CardHeader>
    <CardContent
      variant="standard"
      class="space-y-4"
    >
      <form
        class="space-y-4"
        @submit.prevent="onSubmit"
      >
        <Alert
          v-if="errorMessage"
          variant="destructive"
          role="alert"
        >
          <AlertDescription>{{ errorMessage }}</AlertDescription>
        </Alert>

        <div class="grid gap-4 sm:grid-cols-2">
          <FloatingField
            v-slot="{ componentField }"
            name="copyCode"
            label="Kode / Barcode Eksemplar"
            required
          >
            <FormControl>
              <Input
                v-bind="componentField"
                :disabled="submitting"
              />
            </FormControl>
          </FloatingField>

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
        </div>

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
          label="Catatan Pengembalian"
        >
          <FormControl>
            <Textarea
              v-bind="componentField"
              rows="2"
              :disabled="submitting"
            />
          </FormControl>
        </FloatingField>

        <div class="flex justify-end">
          <Button
            type="submit"
            :disabled="submitting"
          >
            {{ submitting ? 'Memproses...' : 'Catat Pengembalian' }}
          </Button>
        </div>
      </form>

      <div
        v-if="lastSettlement"
        class="space-y-2 rounded-md border bg-muted/30 px-4 py-3 text-sm"
      >
        <p class="font-medium">
          Pengembalian tercatat: {{ lastSettlement.loan.title }} ({{
            lastSettlement.loan.copyCode
          }})
        </p>
        <p
          v-if="lastSettlement.fines.length === 0"
          class="text-xs text-muted-foreground"
        >
          Tidak ada denda yang timbul.
        </p>
        <ul
          v-else
          class="space-y-1 text-xs"
        >
          <li
            v-for="fine in lastSettlement.fines"
            :key="fine.id"
            class="flex justify-between tabular-nums"
          >
            <span>{{ FINE_REASON_LABELS[fine.reason] }}</span>
            <span class="font-medium text-destructive">
              {{ formatRupiah(fine.amountRupiah) }}
            </span>
          </li>
        </ul>
      </div>
    </CardContent>
  </Card>
</template>
