<script setup lang="ts">
import { semesterLabel } from '@mts241alikhlash/web-shared/constants/labels'
import { ArrowRight } from '@lucide/vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Label } from '@mts241alikhlash/ui/label'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { Semester } from '../types'

defineProps<{
  sourceSemesterId: string
  targetSemesterId: string
  sourceOptions: Semester[]
  targetOptions: Semester[]
  sourceSemester?: Semester
  targetSemester?: Semester
  disabled: boolean
}>()

const emit = defineEmits<{
  'update:sourceSemesterId': [value: string]
  'update:targetSemesterId': [value: string]
}>()

function formatSemesterLabel(semester: Semester): string {
  return `${semesterLabel(semester.type.name)} – ${semester.academicYear.name}`
}
</script>

<template>
  <div class="space-y-4">
    <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
      <div class="space-y-1.5">
        <Label for="rollover-source">Dari (Ganjil)</Label>
        <Select
          :model-value="sourceSemesterId"
          :disabled="disabled || sourceOptions.length === 0"
          @update:model-value="emit('update:sourceSemesterId', String($event))"
        >
          <SelectTrigger
            id="rollover-source"
            class="w-full"
          >
            <SelectValue placeholder="Pilih semester asal" />
          </SelectTrigger>
          <SelectContent>
            <SelectItem
              v-for="item in sourceOptions"
              :key="item.id"
              :value="item.id"
            >
              {{ formatSemesterLabel(item) }}
            </SelectItem>
          </SelectContent>
        </Select>
      </div>

      <div class="space-y-1.5">
        <Label for="rollover-target">Ke (Genap)</Label>
        <Select
          :model-value="targetSemesterId"
          :disabled="disabled || targetOptions.length === 0"
          @update:model-value="emit('update:targetSemesterId', String($event))"
        >
          <SelectTrigger
            id="rollover-target"
            class="w-full"
          >
            <SelectValue placeholder="Pilih semester tujuan" />
          </SelectTrigger>
          <SelectContent>
            <SelectItem
              v-for="item in targetOptions"
              :key="item.id"
              :value="item.id"
            >
              {{ formatSemesterLabel(item) }}
            </SelectItem>
          </SelectContent>
        </Select>
      </div>
    </div>

    <div
      class="flex items-center justify-between gap-3 rounded-md border bg-muted/30 p-3"
    >
      <Badge
        variant="outline"
        class="flex-1 justify-center truncate"
      >
        {{
          sourceSemester
            ? formatSemesterLabel(sourceSemester)
            : 'Tidak ada semester ganjil'
        }}
      </Badge>
      <ArrowRight class="size-4 shrink-0 text-muted-foreground" />
      <Badge
        variant="default"
        class="flex-1 justify-center truncate"
      >
        {{
          targetSemester
            ? formatSemesterLabel(targetSemester)
            : 'Tidak ada tujuan'
        }}
      </Badge>
    </div>

    <p
      v-if="sourceSemester && !targetSemester"
      class="text-center text-xs text-warning"
    >
      Semester Genap untuk tahun ajaran ini belum dibuat.
    </p>
  </div>
</template>
