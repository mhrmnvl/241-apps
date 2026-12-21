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
import { AcademicPeriodFilter, type Semester } from '@/features/lookup/semester'

defineProps<{
  semesters: Semester[]
  gradeLevels: number[]
  classroomOptions: { id: string; label: string }[]
}>()

const selectedSemesterId = defineModel<string>('semesterId', { required: true })
const selectedGrade = defineModel<string>('grade', { required: true })
const selectedClassroom = defineModel<string>('classroom', { required: true })

const id = useId()
</script>

<template>
  <AcademicPeriodFilter
    v-if="semesters.length > 0"
    v-model:semester-id="selectedSemesterId"
    :semesters="semesters"
  />

  <FloatingLabelField
    label="Tingkat"
    :for="`${id}-grade`"
    :floating="Boolean(selectedGrade)"
    class="w-fit min-w-28"
  >
    <Select
      v-model="selectedGrade"
      :disabled="gradeLevels.length === 0"
    >
      <SelectTrigger
        :id="`${id}-grade`"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem
          v-for="level in gradeLevels"
          :key="level"
          :value="String(level)"
        >
          Tingkat {{ level }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>

  <FloatingLabelField
    label="Kelas"
    :for="`${id}-classroom`"
    :floating="Boolean(selectedClassroom)"
    class="w-fit min-w-28"
  >
    <Select
      v-model="selectedClassroom"
      :disabled="!selectedGrade || classroomOptions.length === 0"
    >
      <SelectTrigger
        :id="`${id}-classroom`"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem
          v-for="cls in classroomOptions"
          :key="cls.id"
          :value="cls.id"
        >
          {{ cls.label }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>
</template>
