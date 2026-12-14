<script setup lang="ts">
import { AppCombobox } from '@mts241alikhlash/ui'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { ClassroomOption, GradeOption } from '../types'
import ActivityClassroomPicker from './ActivityClassroomPicker.vue'

defineProps<{
  gradeId: string
  grades: GradeOption[]
  classrooms: ClassroomOption[]
  visibleClassrooms: ClassroomOption[]
  subjectOptions: { value: string; label: string }[]
  packageOptions: { value: string; label: string }[]
  isOffline: boolean
}>()
</script>

<template>
  <FloatingField
    v-slot="{ value, handleChange }"
    name="gradeId"
    label="Tingkat"
    required
  >
    <div class="content-start">
      <Select
        :model-value="typeof value === 'string' && value ? value : undefined"
        @update:model-value="handleChange"
      >
        <FormControl>
          <SelectTrigger class="w-full"><SelectValue /></SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem
            v-for="grade in grades"
            :key="grade.id"
            :value="grade.id"
          >
            {{ grade.label }}
          </SelectItem>
        </SelectContent>
      </Select>
    </div>
  </FloatingField>

  <ActivityClassroomPicker
    :grade-id="gradeId"
    :classrooms="classrooms"
    :visible-classrooms="visibleClassrooms"
  />

  <FloatingField
    v-slot="{ value, handleChange }"
    name="subjectId"
    label="Mata pelajaran"
    required
    always-float
  >
    <div class="content-start">
      <FormControl>
        <AppCombobox
          :model-value="typeof value === 'string' ? value : ''"
          :options="subjectOptions"
          placeholder="Pilih mata pelajaran"
          @update:model-value="handleChange"
        />
      </FormControl>
    </div>
  </FloatingField>

  <FloatingField
    v-if="!isOffline"
    v-slot="{ value, handleChange }"
    name="packageId"
    label="Paket soal"
    always-float
  >
    <div class="content-start">
      <FormControl>
        <AppCombobox
          :model-value="typeof value === 'string' ? value : ''"
          :options="packageOptions"
          placeholder="Boleh dikosongkan, paket bisa dipasang nanti"
          @update:model-value="handleChange"
        />
      </FormControl>
    </div>
  </FloatingField>
</template>
