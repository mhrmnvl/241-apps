<script setup lang="ts">
import { Trash2 } from '@lucide/vue'
import { AppCombobox, type ComboboxOption } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
  type AcceptableValue,
} from '@mts241alikhlash/ui/select'
import {
  INCOME_RANGE_OPTIONS,
  PARENT_RELATION_OPTIONS,
  type IncomeRange,
  type ParentRelation,
} from '@/features/academic/parent'
import type { StudentWizardParent } from '../../types'

defineProps<{
  index: number
  parent: StudentWizardParent
  occupationOptions: ComboboxOption[]
}>()

const emit = defineEmits<{
  remove: []
  update: [patch: Partial<StudentWizardParent>]
}>()

function toRelation(val: AcceptableValue): ParentRelation {
  if (val === 'MOTHER' || val === 'GUARDIAN') return val
  return 'FATHER'
}

function toIncome(val: AcceptableValue): IncomeRange | '' {
  const valid = INCOME_RANGE_OPTIONS.find((item) => item.value === val)
  return valid ? valid.value : ''
}
</script>

<template>
  <Card gap="none">
    <CardHeader standard>
      <CardTitle>Orang Tua / Wali #{{ index + 1 }}</CardTitle>
      <Button
        type="button"
        variant="ghost"
        size="icon"
        aria-label="Hapus orang tua"
        class="text-destructive"
        @click="emit('remove')"
      >
        <Trash2 class="size-4" />
      </Button>
    </CardHeader>
    <CardContent class="grid items-start gap-4 p-4 md:grid-cols-2">
      <FloatingLabelField
        label="Hubungan"
        :for="`parent-rel-${index}`"
        always-float
      >
        <Select
          :model-value="parent.relation"
          @update:model-value="
            (val) => emit('update', { relation: toRelation(val) })
          "
        >
          <SelectTrigger
            :id="`parent-rel-${index}`"
            class="w-full"
          >
            <SelectValue placeholder="Pilih hubungan" />
          </SelectTrigger>
          <SelectContent>
            <SelectItem
              v-for="r in PARENT_RELATION_OPTIONS"
              :key="r.value"
              :value="r.value"
            >
              {{ r.label }}
            </SelectItem>
          </SelectContent>
        </Select>
      </FloatingLabelField>

      <FloatingLabelField
        label="Nama Lengkap"
        :for="`parent-name-${index}`"
        :has-value="Boolean(parent.name)"
      >
        <Input
          :id="`parent-name-${index}`"
          :model-value="parent.name"
          maxlength="100"
          @update:model-value="(val) => emit('update', { name: String(val) })"
        />
      </FloatingLabelField>

      <FloatingLabelField
        label="NIK (16 digit)"
        :for="`parent-nik-${index}`"
        :has-value="Boolean(parent.nik)"
      >
        <Input
          :id="`parent-nik-${index}`"
          :model-value="parent.nik"
          maxlength="16"
          inputmode="numeric"
          @update:model-value="(val) => emit('update', { nik: String(val) })"
        />
      </FloatingLabelField>

      <FloatingLabelField
        label="Tempat Lahir"
        :for="`parent-bplace-${index}`"
        :has-value="Boolean(parent.birthPlace)"
      >
        <Input
          :id="`parent-bplace-${index}`"
          :model-value="parent.birthPlace"
          maxlength="100"
          @update:model-value="
            (val) => emit('update', { birthPlace: String(val) })
          "
        />
      </FloatingLabelField>

      <FloatingLabelField
        label="Tanggal Lahir"
        :for="`parent-bdate-${index}`"
        always-float
      >
        <Input
          :id="`parent-bdate-${index}`"
          type="date"
          :model-value="parent.birthDate"
          @update:model-value="
            (val) => emit('update', { birthDate: String(val) })
          "
        />
      </FloatingLabelField>

      <FloatingLabelField
        label="Pekerjaan"
        :for="`parent-occ-${index}`"
        always-float
      >
        <AppCombobox
          :id="`parent-occ-${index}`"
          :model-value="parent.occupationId"
          :options="occupationOptions"
          placeholder="Pilih pekerjaan"
          search-placeholder="Cari pekerjaan..."
          empty-text="Pekerjaan tidak ditemukan."
          @update:model-value="
            (val) => emit('update', { occupationId: val ?? '' })
          "
        />
      </FloatingLabelField>

      <FloatingLabelField
        label="Penghasilan (opsional)"
        :for="`parent-inc-${index}`"
        always-float
      >
        <Select
          :model-value="parent.income"
          @update:model-value="
            (val) => emit('update', { income: toIncome(val) })
          "
        >
          <SelectTrigger
            :id="`parent-inc-${index}`"
            class="w-full"
          >
            <SelectValue placeholder="Pilih penghasilan" />
          </SelectTrigger>
          <SelectContent>
            <SelectItem
              v-for="opt in INCOME_RANGE_OPTIONS"
              :key="opt.value"
              :value="opt.value"
            >
              {{ opt.label }}
            </SelectItem>
          </SelectContent>
        </Select>
      </FloatingLabelField>

      <FloatingLabelField
        label="No. HP (opsional)"
        :for="`parent-phone-${index}`"
        :has-value="Boolean(parent.phone)"
      >
        <Input
          :id="`parent-phone-${index}`"
          :model-value="parent.phone"
          maxlength="15"
          @update:model-value="(val) => emit('update', { phone: String(val) })"
        />
      </FloatingLabelField>
    </CardContent>
  </Card>
</template>
