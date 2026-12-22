<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { Plus, Trash2 } from '@lucide/vue'
import {
  AppCombobox,
  FormattedNumberInput,
  type ComboboxOption,
} from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'

defineProps<{
  itemKeys: string[]
  activeFeeTypeOptions: ComboboxOption[]
  totalAmount: number
  itemsError?: string
  submitting?: boolean
}>()

const emit = defineEmits<{
  addItem: []
  removeItem: [index: number]
  selectFeeType: [
    payload: {
      index: number
      feeTypeId: string
      apply: (value: string) => void
    },
  ]
}>()
</script>

<template>
  <Card gap="none">
    <CardHeader standard>
      <CardTitle size="md">Komponen Biaya</CardTitle>
      <Button
        type="button"
        class="shrink-0"
        :disabled="submitting"
        data-testid="add-package-item-button"
        @click="emit('addItem')"
      >
        <Plus aria-hidden="true" />
        Tambah
      </Button>
    </CardHeader>

    <CardContent
      variant="standard"
      class="space-y-3"
    >
      <div
        v-for="(key, index) in itemKeys"
        :key="key"
        class="grid gap-3 rounded-md border p-3 sm:grid-cols-12 sm:items-end"
      >
        <FloatingField
          v-slot="{ value, handleChange }"
          :name="`items[${index}].feeTypeId`"
          label="Jenis Biaya"
          required
          always-float
          class="sm:col-span-7"
        >
          <FormControl>
            <AppCombobox
              :model-value="typeof value === 'string' ? value : ''"
              :options="activeFeeTypeOptions"
              :disabled="submitting"
              placeholder="Pilih jenis biaya"
              :data-testid="`package-item-fee-type-${index}`"
              @update:model-value="
                (val) =>
                  emit('selectFeeType', {
                    index,
                    feeTypeId: String(val ?? ''),
                    apply: (next) => handleChange(next),
                  })
              "
            />
          </FormControl>
        </FloatingField>

        <FloatingField
          v-slot="{ value, handleChange }"
          :name="`items[${index}].amount`"
          label="Nominal"
          required
          always-float
          class="sm:col-span-4"
        >
          <FormControl>
            <FormattedNumberInput
              :model-value="value"
              prefix="Rp "
              thousands
              numeric
              :disabled="submitting"
              :data-testid="`package-item-amount-${index}`"
              @update:model-value="handleChange"
            />
          </FormControl>
        </FloatingField>

        <div class="flex justify-end sm:col-span-1">
          <Button
            type="button"
            variant="ghost"
            size="icon"
            :disabled="itemKeys.length <= 1 || submitting"
            :aria-label="`Hapus komponen ${index + 1}`"
            :data-testid="`remove-package-item-${index}`"
            @click="emit('removeItem', index)"
          >
            <Trash2
              class="text-destructive"
              aria-hidden="true"
            />
          </Button>
        </div>
      </div>

      <Alert
        v-if="itemsError"
        variant="destructive"
        role="alert"
      >
        <AlertDescription>{{ itemsError }}</AlertDescription>
      </Alert>

      <div
        class="flex items-center justify-between rounded-md border bg-muted/30 px-4 py-2"
        data-testid="fee-package-total"
      >
        <span class="text-control text-muted-foreground"
          >Total Nilai Paket</span
        >
        <span class="font-semibold tabular-nums text-foreground">
          {{ formatRupiah(totalAmount) }}
        </span>
      </div>
    </CardContent>
  </Card>
</template>
