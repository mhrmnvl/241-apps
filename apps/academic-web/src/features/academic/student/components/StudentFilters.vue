<script setup lang="ts">
import { computed } from 'vue'
import { SelectFilter } from '@mts241alikhlash/ui'
import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import type { Classroom } from '@/features/academic/classroom'
import type { Grade } from '@/features/academic/grade'

const props = defineProps<{
  gradeId: string
  classroomId: string
  grades: Grade[]
  classrooms: Classroom[]
}>()

const emit = defineEmits<{
  'update:gradeId': [value: string]
  'update:classroomId': [value: string]
}>()

const gradeOptions = computed(() => [
  { value: 'all', label: 'Semua Tingkat' },
  ...props.grades.map(({ id, name }) => ({
    value: id,
    label: gradeText(name),
  })),
])

const classroomOptions = computed(() => [
  { value: 'all', label: 'Semua Kelas' },
  ...props.classrooms.map(({ id, code }) => ({ value: id, label: code })),
])
</script>

<template>
  <SelectFilter
    :model-value="gradeId"
    label="Tingkat"
    :options="gradeOptions"
    class="min-w-32"
    @update:model-value="emit('update:gradeId', $event)"
  />
  <SelectFilter
    :model-value="classroomId"
    label="Kelas"
    :options="classroomOptions"
    class="min-w-32"
    @update:model-value="emit('update:classroomId', $event)"
  />
</template>
