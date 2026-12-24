<script setup lang="ts">
import { currentYearWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, useId } from 'vue'
import type { FilterOption } from '@mts241alikhlash/web-shared/types/filter.types'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { AcademicPeriodFilter, type Semester } from '@/features/lookup/semester'
import {
  EVERY_CLASSROOM,
  EVERY_GRADE,
} from '@/features/lookup/teaching-assignment'
import { MONTH_NAMES } from '@mts241alikhlash/web-shared/constants/labels'

defineProps<{
  semesters: Semester[]
  gradeFilterOptions: FilterOption[]
  classroomFilterOptions: FilterOption[]
}>()

const semesterId = defineModel<string>('semesterId', { required: true })
const gradeId = defineModel<string>('gradeId', { required: true })
const classroomId = defineModel<string>('classroomId', { required: true })
const selectedMonth = defineModel<number>('selectedMonth', { required: true })
const selectedYear = defineModel<number>('selectedYear', { required: true })

const filterId = useId()
const monthOptions: FilterOption[] = MONTH_NAMES.map((label, i) => ({
  value: String(i + 1),
  label,
}))

const yearFilterOptions = computed<FilterOption[]>(() => {
  const current = currentYearWib()
  return [current - 2, current - 1, current, current + 1].map((y) => ({
    value: String(y),
    label: String(y),
  }))
})

const gradeModel = computed({
  get: () => gradeId.value,
  set: (value: string) => {
    gradeId.value = value || EVERY_GRADE
  },
})

const classroomModel = computed({
  get: () => classroomId.value || EVERY_CLASSROOM,
  set: (value: string) => {
    classroomId.value = value === EVERY_CLASSROOM ? '' : value
  },
})

const selectedMonthStr = computed({
  get: () => String(selectedMonth.value),
  set: (val: string) => {
    selectedMonth.value = Number(val)
  },
})

const selectedYearStr = computed({
  get: () => String(selectedYear.value),
  set: (val: string) => {
    selectedYear.value = Number(val)
  },
})
</script>

<template>
  <div class="flex flex-wrap items-end gap-2">
    <AcademicPeriodFilter
      v-model:semester-id="semesterId"
      :semesters="semesters"
    />

    <FloatingLabelField
      label="Tingkat"
      :for="`${filterId}-grade`"
      class="w-fit min-w-28"
      floating
    >
      <Select v-model="gradeModel">
        <SelectTrigger
          :id="`${filterId}-grade`"
          class="w-full"
        >
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          <SelectItem :value="EVERY_GRADE">Semua</SelectItem>
          <SelectItem
            v-for="g in gradeFilterOptions"
            :key="g.value"
            :value="g.value"
          >
            {{ g.label }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingLabelField>

    <FloatingLabelField
      label="Kelas"
      :for="`${filterId}-classroom`"
      class="w-fit min-w-28"
      floating
    >
      <Select v-model="classroomModel">
        <SelectTrigger
          :id="`${filterId}-classroom`"
          class="w-full"
        >
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          <SelectItem :value="EVERY_CLASSROOM">Semua</SelectItem>
          <SelectItem
            v-for="c in classroomFilterOptions"
            :key="c.value"
            :value="c.value"
          >
            {{ c.label }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingLabelField>

    <FloatingLabelField
      label="Bulan"
      :for="`${filterId}-month`"
      class="w-fit min-w-36"
      floating
    >
      <Select v-model="selectedMonthStr">
        <SelectTrigger
          :id="`${filterId}-month`"
          class="w-full"
        >
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          <SelectItem
            v-for="m in monthOptions"
            :key="m.value"
            :value="m.value"
          >
            {{ m.label }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingLabelField>

    <FloatingLabelField
      label="Tahun"
      :for="`${filterId}-year`"
      class="w-fit min-w-28"
      floating
    >
      <Select v-model="selectedYearStr">
        <SelectTrigger
          :id="`${filterId}-year`"
          class="w-full"
        >
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          <SelectItem
            v-for="y in yearFilterOptions"
            :key="y.value"
            :value="y.value"
          >
            {{ y.label }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingLabelField>
  </div>
</template>
