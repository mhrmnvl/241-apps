<script setup lang="ts">
import { useId } from 'vue'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import type { GradingSchedule } from '@/features/exam-grading/types'

defineProps<{
  subjectOptions: string[]
  gradeOptions: string[]
  schedulesAfterGrade: GradingSchedule[]
  selectedSubject: string
  selectedGrade: string
  selectedClassId: string
  classOptionLabel: (schedule: GradingSchedule) => string
}>()

const emit = defineEmits<{
  'update:selectedSubject': [value: string]
  'update:selectedGrade': [value: string]
  'update:selectedClassId': [value: string]
}>()

const subjectFieldId = useId()
const gradeFieldId = useId()
const classFieldId = useId()
</script>

<template>
  <FloatingLabelField
    v-if="subjectOptions.length > 1"
    label="Mata Pelajaran"
    :for="subjectFieldId"
    class="w-full"
    floating
  >
    <Select
      :model-value="selectedSubject"
      @update:model-value="
        emit('update:selectedSubject', String($event ?? 'ALL'))
      "
    >
      <SelectTrigger
        :id="subjectFieldId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">
          Semua Mapel ({{ subjectOptions.length }})
        </SelectItem>
        <SelectItem
          v-for="subject in subjectOptions"
          :key="subject"
          :value="subject"
        >
          {{ subject }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>

  <FloatingLabelField
    v-if="gradeOptions.length > 1"
    label="Tingkat"
    :for="gradeFieldId"
    class="w-full"
    floating
  >
    <Select
      :model-value="selectedGrade"
      @update:model-value="
        emit('update:selectedGrade', String($event ?? 'ALL'))
      "
    >
      <SelectTrigger
        :id="gradeFieldId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua Tingkat</SelectItem>
        <SelectItem
          v-for="grade in gradeOptions"
          :key="grade"
          :value="grade"
        >
          Tingkat {{ gradeText(grade) }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>

  <FloatingLabelField
    v-if="schedulesAfterGrade.length > 1"
    label="Kelas"
    :for="classFieldId"
    class="w-full"
    floating
  >
    <Select
      :model-value="selectedClassId"
      @update:model-value="
        emit('update:selectedClassId', String($event ?? 'ALL'))
      "
    >
      <SelectTrigger
        :id="classFieldId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">
          Semua Kelas ({{ schedulesAfterGrade.length }})
        </SelectItem>
        <SelectItem
          v-for="schedule in schedulesAfterGrade"
          :key="schedule.id"
          :value="schedule.id"
        >
          {{ classOptionLabel(schedule) }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>
</template>
