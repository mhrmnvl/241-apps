<script setup lang="ts">
import { computed } from 'vue'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'

interface Option {
  id: string
  name: string
}

const props = defineProps<{
  semesters: Option[]
  classrooms: Option[]
  fullWidth?: boolean
}>()

const semesterId = defineModel<string>('semesterId', { required: true })
const classroomId = defineModel<string>('classroomId', { required: true })

const semesterPlaceholder = computed(() =>
  props.semesters.length ? 'Belum ada semester aktif' : 'Pilih semester',
)
</script>

<template>
  <Select v-model="semesterId">
    <SelectTrigger
      aria-label="Pilih semester"
      :class="fullWidth ? 'w-full' : 'w-48'"
    >
      <SelectValue :placeholder="semesterPlaceholder" />
    </SelectTrigger>
    <SelectContent>
      <SelectItem
        v-for="semester in semesters"
        :key="semester.id"
        :value="semester.id"
      >
        {{ semester.name }}
      </SelectItem>
    </SelectContent>
  </Select>
  <Select v-model="classroomId">
    <SelectTrigger
      aria-label="Pilih kelas"
      :class="fullWidth ? 'w-full' : 'w-40'"
    >
      <SelectValue placeholder="Pilih kelas" />
    </SelectTrigger>
    <SelectContent>
      <SelectItem
        v-for="classroom in classrooms"
        :key="classroom.id"
        :value="classroom.id"
      >
        {{ classroom.name }}
      </SelectItem>
    </SelectContent>
  </Select>
</template>
