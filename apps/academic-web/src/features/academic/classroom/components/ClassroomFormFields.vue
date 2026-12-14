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
import type { AcademicYear } from '@/features/academic/academic-year'
import type { Grade } from '@/features/academic/grade'

defineProps<{
  academicYears: AcademicYear[]
  grades: Grade[]
  submitting: boolean
}>()
</script>

<template>
  <div class="grid grid-cols-1 items-start gap-4 sm:grid-cols-2">
    <FloatingField
      v-slot="{ value, handleChange }"
      name="academicYearId"
      label="Tahun Ajaran"
      required
    >
      <Select
        :model-value="typeof value === 'string' ? value : ''"
        disabled
        @update:model-value="handleChange"
      >
        <FormControl>
          <SelectTrigger class="w-full">
            <SelectValue placeholder="Pilih tahun ajaran" />
          </SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem
            v-for="ay in academicYears"
            :key="ay.id"
            :value="ay.id"
          >
            {{ ay.name }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="gradeId"
      label="Tingkat"
      required
    >
      <Select
        :model-value="typeof value === 'string' ? value : ''"
        :disabled="submitting"
        @update:model-value="handleChange"
      >
        <FormControl>
          <SelectTrigger class="w-full">
            <SelectValue placeholder="Pilih tingkat" />
          </SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem
            v-for="grade in grades"
            :key="grade.id"
            :value="grade.id"
          >
            {{ grade.name }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingField>

    <FloatingField
      v-slot="{ componentField }"
      name="code"
      label="Nama Kelas"
      required
    >
      <FormControl>
        <Input
          v-bind="componentField"
          :disabled="submitting"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ componentField }"
      name="name"
      label="Alias"
    >
      <FormControl>
        <Input
          v-bind="componentField"
          :disabled="submitting"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ componentField }"
      name="capacity"
      label="Kapasitas"
      required
    >
      <FormControl>
        <Input
          type="number"
          min="1"
          max="100"
          v-bind="componentField"
          :disabled="submitting"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="isActive"
      label="Status"
      required
    >
      <Select
        :model-value="String(Boolean(value))"
        :disabled="submitting"
        @update:model-value="handleChange($event === 'true')"
      >
        <FormControl>
          <SelectTrigger class="w-full">
            <SelectValue placeholder="Pilih status" />
          </SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem value="true">Aktif</SelectItem>
          <SelectItem value="false">Tidak Aktif</SelectItem>
        </SelectContent>
      </Select>
    </FloatingField>
  </div>
</template>
