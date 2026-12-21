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
import { AcademicPeriodFilter } from '@/features/lookup/semester'

defineProps<{
  gradeOptions: string[]
  classroomOptions: string[]
  fullWidth?: boolean
}>()

const semesterId = defineModel<string>('semesterId', { required: true })
const grade = defineModel<string>('grade', { required: true })
const classroom = defineModel<string>('classroom', { required: true })
const fieldId = useId()
</script>

<template>
  <AcademicPeriodFilter
    v-model:semester-id="semesterId"
    :full-width="fullWidth"
  />
  <FloatingLabelField
    label="Tingkat"
    :for="`${fieldId}-grade`"
    :class="fullWidth ? 'w-full' : 'w-fit min-w-28'"
    floating
  >
    <Select v-model="grade">
      <SelectTrigger
        :id="`${fieldId}-grade`"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua</SelectItem>
        <SelectItem
          v-for="option in gradeOptions"
          :key="option"
          :value="option"
        >
          {{ option }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>
  <FloatingLabelField
    label="Kelas"
    :for="`${fieldId}-class`"
    :class="fullWidth ? 'w-full' : 'w-fit min-w-28'"
    floating
  >
    <Select v-model="classroom">
      <SelectTrigger
        :id="`${fieldId}-class`"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua</SelectItem>
        <SelectItem
          v-for="option in classroomOptions"
          :key="option"
          :value="option"
        >
          {{ option }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>
</template>
