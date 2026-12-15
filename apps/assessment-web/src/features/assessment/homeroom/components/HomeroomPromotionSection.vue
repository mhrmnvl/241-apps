<script setup lang="ts">
import { computed, useId } from 'vue'
import { FormattedNumberInput } from '@mts241alikhlash/ui'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  type AcceptableValue,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import {
  parsePromotionSelect,
  SELECT_NONE,
} from '../composables/useHomeroomStudentDraft'
import type { HomeroomStudentDto } from '../types'

defineProps<{
  isEvenSemester: boolean
  disabled?: boolean
}>()

const form = defineModel<HomeroomStudentDto>({ required: true })
const id = useId()

const ABSENCE = [
  ['sickDays', 'Sakit'],
  ['excusedDays', 'Izin'],
  ['absentDays', 'Tanpa keterangan'],
] as const

type AbsenceKey = (typeof ABSENCE)[number][0]

const homeroomNote = computed({
  get: () => form.value.homeroomNote ?? '',
  set: (value: string | number) => {
    form.value.homeroomNote = String(value) || null
  },
})

const promotionTarget = computed({
  get: () => form.value.promotionTarget ?? '',
  set: (value: string | number) => {
    form.value.promotionTarget = String(value) || null
  },
})

function updateAbsence(
  field: AbsenceKey,
  value: string | number | null | undefined,
) {
  form.value[field] = Number(value) || 0
}

function updatePromotion(value: AcceptableValue) {
  form.value.promotionStatus = parsePromotionSelect(value)
}
</script>

<template>
  <Card gap="none">
    <CardHeader standard>
      <CardTitle size="md">Ketidakhadiran</CardTitle>
    </CardHeader>
    <CardContent
      variant="standard"
      class="space-y-2"
    >
      <div class="grid gap-x-4 gap-y-2 sm:grid-cols-3">
        <FloatingLabelField
          v-for="[field, label] in ABSENCE"
          :key="field"
          :label="label"
          :for="`${id}-${field}`"
          floating
        >
          <FormattedNumberInput
            :id="`${id}-${field}`"
            :model-value="form[field]"
            numeric
            suffix=" hari"
            :max-digits="3"
            @update:model-value="(v) => updateAbsence(field, v)"
          />
        </FloatingLabelField>
      </div>
    </CardContent>
  </Card>

  <Card gap="none">
    <CardHeader standard>
      <CardTitle size="md">Catatan Wali Kelas</CardTitle>
    </CardHeader>
    <CardContent
      variant="standard"
      class="space-y-2"
    >
      <FloatingLabelField
        label="Catatan wali kelas"
        :for="`${id}-note`"
        floating
      >
        <Textarea
          :id="`${id}-note`"
          v-model="homeroomNote"
          rows="3"
          maxlength="500"
        />
      </FloatingLabelField>
    </CardContent>
  </Card>

  <Card
    v-if="isEvenSemester"
    gap="none"
  >
    <CardHeader standard>
      <CardTitle size="md">Kenaikan Kelas</CardTitle>
    </CardHeader>
    <CardContent variant="standard">
      <div class="grid gap-x-4 gap-y-2 sm:grid-cols-2">
        <FloatingLabelField
          label="Kenaikan kelas"
          :for="`${id}-promotion`"
          floating
        >
          <Select
            :disabled="disabled"
            :model-value="form.promotionStatus ?? SELECT_NONE"
            @update:model-value="updatePromotion"
          >
            <SelectTrigger
              :id="`${id}-promotion`"
              class="w-full"
            >
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem :value="SELECT_NONE">Belum ditentukan</SelectItem>
              <SelectItem value="PROMOTED">Naik ke kelas</SelectItem>
              <SelectItem value="RETAINED">Tinggal di kelas</SelectItem>
            </SelectContent>
          </Select>
        </FloatingLabelField>
        <FloatingLabelField
          label="Kelas tujuan"
          :for="`${id}-target`"
          floating
        >
          <Input
            :id="`${id}-target`"
            v-model="promotionTarget"
            maxlength="50"
          />
        </FloatingLabelField>
      </div>
    </CardContent>
  </Card>
</template>
