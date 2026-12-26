<script setup lang="ts">
import { computed, ref, useId, watch } from 'vue'
import { Button } from '@mts241alikhlash/ui/button'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  type AcceptableValue,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import {
  findActive,
  semesterOfYear,
} from '@mts241alikhlash/web-shared/utils/academic-period'
import type { PeriodSemester } from '../types'

const props = defineProps<{
  semesters: PeriodSemester[]
  fullWidth?: boolean
  failed?: boolean
}>()
const emit = defineEmits<{ retry: [] }>()
const semesterId = defineModel<string>('semesterId', { default: '' })

const id = useId()
const yearId = ref('')

const sortKey = (item: PeriodSemester) =>
  [item.academicYear?.name, item.startDate, item.type?.name ?? '-'].join(' ')
const inOrder = computed(() =>
  [...props.semesters].sort((a, b) => sortKey(a).localeCompare(sortKey(b))),
)
const years = computed(() => {
  const names = new Map(
    inOrder.value.map((item) => [
      item.academicYearId,
      item.academicYear?.name ?? '-',
    ]),
  )
  return [...names].map(([value, label]) => ({ value, label })).reverse()
})
const yearSemesters = computed(() =>
  inOrder.value.filter((item) => item.academicYearId === yearId.value),
)
const emptyText = computed(() =>
  props.semesters.length > 0 && !semesterId.value
    ? 'Belum ada semester aktif'
    : '',
)

const chosen = () =>
  props.semesters.find((item) => item.id === semesterId.value) ?? null

watch(
  () => props.semesters,
  (list) => {
    const start = chosen() ?? findActive(list)
    if (!start) return
    yearId.value = start.academicYearId
    semesterId.value = start.id
  },
  { immediate: true },
)

watch(semesterId, () => {
  yearId.value = chosen()?.academicYearId ?? yearId.value
})

function chooseYear(value: AcceptableValue) {
  if (typeof value !== 'string') return
  yearId.value = value
  semesterId.value = semesterOfYear(inOrder.value, value)?.id ?? ''
}
</script>

<template>
  <FloatingLabelField
    label="Tahun Ajaran"
    :for="`${id}-year`"
    :class="fullWidth ? 'w-full' : 'w-fit min-w-36'"
    :floating="Boolean(yearId)"
  >
    <Select
      :model-value="yearId"
      @update:model-value="chooseYear"
    >
      <SelectTrigger
        :id="`${id}-year`"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem
          v-for="year in years"
          :key="year.value"
          :value="year.value"
        >
          {{ year.label }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>
  <FloatingLabelField
    label="Semester"
    :for="`${id}-semester`"
    :class="fullWidth ? 'w-full' : 'w-fit min-w-28'"
    :floating="Boolean(semesterId || emptyText)"
  >
    <Select v-model="semesterId">
      <SelectTrigger
        :id="`${id}-semester`"
        class="w-full"
      >
        <SelectValue :placeholder="emptyText" />
      </SelectTrigger>
      <SelectContent>
        <SelectItem
          v-for="item in yearSemesters"
          :key="item.id"
          :value="item.id"
        >
          {{ item.type?.name ?? '-' }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>
  <p
    v-if="failed"
    role="alert"
    class="flex items-center gap-2 text-control text-destructive"
  >
    Daftar semester belum bisa dimuat.
    <Button
      type="button"
      variant="outline"
      size="sm"
      @click="emit('retry')"
    >
      Coba lagi
    </Button>
  </p>
</template>
