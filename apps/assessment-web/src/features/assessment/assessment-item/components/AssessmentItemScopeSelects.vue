<script setup lang="ts">
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { FilterOption } from '@mts241alikhlash/web-shared/types/filter.types'

defineProps<{
  gradeOptions: FilterOption[]
  classroomOptions: FilterOption[]
  subjectOptions: FilterOption[]
  typeOptions: FilterOption[]
}>()

const emit = defineEmits<{
  gradeChange: [gradeId: string]
  classroomChange: [classroomId: string]
}>()
</script>

<template>
  <div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
    <FloatingField
      v-slot="{ value, handleChange }"
      name="gradeId"
      label="Tingkat"
      required
    >
      <FormControl>
        <Select
          :model-value="String(value ?? '')"
          @update:model-value="
            (next) => {
              const str = String(next ?? '')
              handleChange(str)
              emit('gradeChange', str)
            }
          "
        >
          <SelectTrigger class="w-full">
            <SelectValue placeholder="Pilih tingkat" />
          </SelectTrigger>
          <SelectContent>
            <SelectItem
              v-for="opt in gradeOptions"
              :key="opt.value"
              :value="opt.value"
            >
              {{ opt.label }}
            </SelectItem>
          </SelectContent>
        </Select>
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="classroomId"
      label="Kelas"
      required
    >
      <FormControl>
        <Select
          :model-value="String(value ?? '')"
          :disabled="classroomOptions.length === 0"
          @update:model-value="
            (next) => {
              const str = String(next ?? '')
              handleChange(str)
              emit('classroomChange', str)
            }
          "
        >
          <SelectTrigger class="w-full">
            <SelectValue placeholder="Pilih kelas" />
          </SelectTrigger>
          <SelectContent>
            <SelectItem
              v-for="opt in classroomOptions"
              :key="opt.value"
              :value="opt.value"
            >
              {{ opt.label }}
            </SelectItem>
          </SelectContent>
        </Select>
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="subjectId"
      label="Mata Pelajaran"
      required
    >
      <FormControl>
        <Select
          :model-value="String(value ?? '')"
          :disabled="subjectOptions.length === 0"
          @update:model-value="(next) => handleChange(String(next ?? ''))"
        >
          <SelectTrigger class="w-full">
            <SelectValue placeholder="Pilih mata pelajaran" />
          </SelectTrigger>
          <SelectContent>
            <SelectItem
              v-for="opt in subjectOptions"
              :key="opt.value"
              :value="opt.value"
            >
              {{ opt.label }}
            </SelectItem>
          </SelectContent>
        </Select>
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="type"
      label="Tipe"
      required
    >
      <FormControl>
        <Select
          :model-value="String(value ?? '')"
          @update:model-value="(next) => handleChange(String(next ?? ''))"
        >
          <SelectTrigger class="w-full">
            <SelectValue placeholder="Pilih tipe" />
          </SelectTrigger>
          <SelectContent>
            <SelectItem
              v-for="opt in typeOptions"
              :key="opt.value"
              :value="opt.value"
            >
              {{ opt.label }}
            </SelectItem>
          </SelectContent>
        </Select>
      </FormControl>
    </FloatingField>
  </div>
</template>
