<script setup lang="ts">
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'

defineProps<{
  gradeOptions: string[]
  classroomOptions: string[]
  allValue: string
}>()

const selectedGrade = defineModel<string>('grade', { required: true })
const selectedClassroom = defineModel<string>('classroom', { required: true })
</script>

<template>
  <FloatingLabelField
    v-if="gradeOptions.length > 0"
    label="Tingkat"
    :floating="Boolean(selectedGrade)"
    class="w-fit min-w-28"
  >
    <Select v-model="selectedGrade">
      <SelectTrigger class="w-full">
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem :value="allValue">Semua</SelectItem>
        <SelectItem
          v-for="grade in gradeOptions"
          :key="grade"
          :value="grade"
        >
          {{ grade }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>

  <FloatingLabelField
    v-if="classroomOptions.length > 0"
    label="Kelas"
    :floating="Boolean(selectedClassroom)"
    class="w-fit min-w-28"
  >
    <Select v-model="selectedClassroom">
      <SelectTrigger class="w-full">
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem :value="allValue">Semua</SelectItem>
        <SelectItem
          v-for="cls in classroomOptions"
          :key="cls"
          :value="cls"
        >
          {{ cls }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>
</template>
