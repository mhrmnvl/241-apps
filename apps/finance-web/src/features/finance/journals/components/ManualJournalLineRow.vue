<script setup lang="ts">
import { Trash2 } from '@lucide/vue'
import {
  AppCombobox,
  FormattedNumberInput,
  type ComboboxOption,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'

defineProps<{
  index: number
  accountOptions: ComboboxOption[]
  fundOptions: ComboboxOption[]
  fundRequired: boolean
  canRemove: boolean
  disabled?: boolean
}>()

const emit = defineEmits<{
  remove: []
}>()
</script>

<template>
  <div class="grid gap-3 rounded-md border p-3 sm:grid-cols-12 sm:items-end">
    <div class="sm:col-span-4">
      <FloatingField
        v-slot="{ value, handleChange }"
        :name="`lines[${index}].accountId`"
        label="Akun COA"
        required
        always-float
      >
        <FormControl>
          <AppCombobox
            :model-value="typeof value === 'string' ? value : ''"
            :options="accountOptions"
            :disabled="disabled"
            placeholder="Pilih akun COA"
            @update:model-value="handleChange"
          />
        </FormControl>
      </FloatingField>
    </div>

    <div class="sm:col-span-3">
      <FloatingField
        v-slot="{ value, handleChange }"
        :name="`lines[${index}].fundId`"
        :label="fundRequired ? 'Pos (Wajib untuk Kas)' : 'Pos (Opsional)'"
        :required="fundRequired"
        always-float
      >
        <FormControl>
          <AppCombobox
            :model-value="typeof value === 'string' ? value : ''"
            :options="fundOptions"
            :disabled="disabled"
            placeholder="Tanpa pos"
            @update:model-value="handleChange"
          />
        </FormControl>
      </FloatingField>
    </div>

    <div class="sm:col-span-2">
      <FloatingField
        v-slot="{ value, handleChange }"
        :name="`lines[${index}].debit`"
        label="Debit"
        always-float
      >
        <FormControl>
          <FormattedNumberInput
            :model-value="value"
            prefix="Rp "
            thousands
            numeric
            :data-testid="`journal-line-${index}-debit`"
            :disabled="disabled"
            @update:model-value="handleChange"
          />
        </FormControl>
      </FloatingField>
    </div>

    <div class="sm:col-span-2">
      <FloatingField
        v-slot="{ value, handleChange }"
        :name="`lines[${index}].credit`"
        label="Kredit"
        always-float
      >
        <FormControl>
          <FormattedNumberInput
            :model-value="value"
            prefix="Rp "
            thousands
            numeric
            :data-testid="`journal-line-${index}-credit`"
            :disabled="disabled"
            @update:model-value="handleChange"
          />
        </FormControl>
      </FloatingField>
    </div>

    <div class="flex justify-end sm:col-span-1">
      <Button
        type="button"
        variant="ghost"
        size="icon"
        aria-label="Hapus baris"
        :disabled="!canRemove || disabled"
        @click="emit('remove')"
      >
        <Trash2 aria-hidden="true" />
      </Button>
    </div>

    <div class="sm:col-span-12">
      <FloatingField
        v-slot="{ componentField }"
        :name="`lines[${index}].memo`"
        label="Catatan Baris (Opsional)"
      >
        <FormControl>
          <Input
            v-bind="componentField"
            :disabled="disabled"
          />
        </FormControl>
      </FloatingField>
    </div>
  </div>
</template>
