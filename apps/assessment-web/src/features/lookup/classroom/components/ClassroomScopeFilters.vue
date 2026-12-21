<script setup lang="ts">
import { useId } from 'vue'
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
import type { ScopedClassroom } from '../composables/useScopedClassrooms'

const props = defineProps<{
  semesters: Semester[]
  gradeOptions: FilterOption[]
  classrooms: ScopedClassroom[]
  fullWidth?: boolean
  withoutAll?: boolean
}>()

const semesterId = defineModel<string>('semesterId', { required: true })
const gradeId = defineModel<string>('gradeId', { required: true })
const classroomId = defineModel<string>('classroomId', { required: true })

const id = useId()
</script>

<template>
  <AcademicPeriodFilter
    v-model:semester-id="semesterId"
    :semesters="semesters"
    :full-width="fullWidth"
  />

  <FloatingLabelField
    label="Tingkat"
    :for="`${id}-grade`"
    :class="fullWidth ? 'w-full' : 'w-fit min-w-28'"
    :floating="!props.withoutAll || gradeId !== EVERY_GRADE"
  >
    <Select
      :model-value="props.withoutAll && gradeId === EVERY_GRADE ? '' : gradeId"
      @update:model-value="(value) => (gradeId = String(value))"
    >
      <SelectTrigger
        :id="`${id}-grade`"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem
          v-if="!withoutAll"
          :value="EVERY_GRADE"
        >
          Semua
        </SelectItem>
        <SelectItem
          v-for="g in gradeOptions"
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
    :for="`${id}-classroom`"
    :class="fullWidth ? 'w-full' : 'w-fit min-w-28'"
    :floating="!props.withoutAll || classroomId !== EVERY_CLASSROOM"
  >
    <Select
      :model-value="
        props.withoutAll && classroomId === EVERY_CLASSROOM ? '' : classroomId
      "
      :disabled="props.withoutAll && gradeId === EVERY_GRADE"
      @update:model-value="(value) => (classroomId = String(value))"
    >
      <SelectTrigger
        :id="`${id}-classroom`"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem
          v-if="!withoutAll"
          :value="EVERY_CLASSROOM"
        >
          Semua
        </SelectItem>
        <SelectItem
          v-for="c in classrooms"
          :key="c.id"
          :value="c.id"
        >
          {{ c.code }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>
</template>
