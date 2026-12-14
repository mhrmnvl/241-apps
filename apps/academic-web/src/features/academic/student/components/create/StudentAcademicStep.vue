<script setup lang="ts">
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { Classroom } from '@/features/academic/classroom'
import type { Grade } from '@/features/academic/grade'

defineProps<{
  grades: Grade[]
  filteredClassrooms: Classroom[]
}>()

const emit = defineEmits<{ clearClassroom: [] }>()
</script>

<template>
  <div class="grid items-start gap-4 md:grid-cols-2">
    <FloatingField
      v-slot="{ componentField }"
      name="nis"
      label="NIS"
      required
    >
      <FormControl>
        <Input
          maxlength="20"
          v-bind="componentField"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ componentField }"
      name="nisn"
      label="NISN"
      required
    >
      <FormControl>
        <Input
          maxlength="20"
          v-bind="componentField"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="gradeId"
      label="Tingkat"
      always-float
    >
      <Select
        :model-value="typeof value === 'string' ? value : ''"
        @update:model-value="
          (val) => {
            handleChange(val)
            emit('clearClassroom')
          }
        "
      >
        <FormControl>
          <SelectTrigger class="w-full">
            <SelectValue placeholder="Pilih tingkat (opsional)" />
          </SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem
            v-for="lvl in grades"
            :key="lvl.id"
            :value="lvl.id"
          >
            {{ lvl.name }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="classroomId"
      label="Kelas"
      always-float
    >
      <Select
        :model-value="typeof value === 'string' ? value : ''"
        @update:model-value="handleChange"
      >
        <FormControl>
          <SelectTrigger class="w-full">
            <SelectValue placeholder="Pilih kelas (opsional)" />
          </SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem
            v-for="cls in filteredClassrooms"
            :key="cls.id"
            :value="cls.id"
          >
            {{ cls.displayName }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingField>
  </div>
</template>
