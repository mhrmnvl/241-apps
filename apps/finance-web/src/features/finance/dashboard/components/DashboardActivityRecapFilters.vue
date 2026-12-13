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
import type { AcademicYearRefItem } from '../../shared/types'

defineProps<{
  academicYears: AcademicYearRefItem[]
  activityOptions: { id: string; name: string }[]
  classOptions: string[]
}>()

const academicYearId = defineModel<string>('academicYearId', {
  required: true,
})
const selectedFeeType = defineModel<string>('selectedFeeType', {
  required: true,
})
const selectedClass = defineModel<string>('selectedClass', {
  required: true,
})

const yearSelectId = useId()
const activitySelectId = useId()
const classSelectId = useId()
</script>

<template>
  <div class="flex flex-wrap items-center gap-3 border-b bg-muted/20 px-4 py-3">
    <FloatingLabelField
      v-if="academicYears.length > 0"
      label="Tahun Ajaran"
      :for="yearSelectId"
      class="w-fit min-w-40"
      floating
    >
      <Select
        v-model="academicYearId"
        data-testid="activity-recap-year-filter"
      >
        <SelectTrigger
          :id="yearSelectId"
          class="w-full"
        >
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          <SelectItem value="ALL">Semua Tahun Ajaran</SelectItem>
          <SelectItem
            v-for="year in academicYears"
            :key="year.id"
            :value="year.id"
          >
            {{ year.name }}{{ year.isActive ? ' (Aktif)' : '' }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingLabelField>

    <FloatingLabelField
      label="Kegiatan"
      :for="activitySelectId"
      class="w-fit min-w-44"
      floating
    >
      <Select
        v-model="selectedFeeType"
        data-testid="activity-recap-activity-filter"
      >
        <SelectTrigger
          :id="activitySelectId"
          class="w-full"
        >
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          <SelectItem value="ALL">Semua Kegiatan</SelectItem>
          <SelectItem
            v-for="activity in activityOptions"
            :key="activity.id"
            :value="activity.id"
          >
            {{ activity.name }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingLabelField>

    <FloatingLabelField
      label="Kelas"
      :for="classSelectId"
      class="w-fit min-w-36"
      floating
    >
      <Select
        v-model="selectedClass"
        data-testid="activity-recap-class-filter"
      >
        <SelectTrigger
          :id="classSelectId"
          class="w-full"
        >
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          <SelectItem value="ALL">Semua Kelas</SelectItem>
          <SelectItem
            v-for="label in classOptions"
            :key="label"
            :value="label"
          >
            {{ label }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingLabelField>
  </div>
</template>
