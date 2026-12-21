<script setup lang="ts">
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { useId } from 'vue'
import type { AcademicYearDto } from '../../shared/types'

withDefaults(
  defineProps<{
    academicYears: AcademicYearDto[]
    fullWidth?: boolean
  }>(),
  { fullWidth: false },
)

const yearFilter = defineModel<string>('yearFilter', { required: true })
const statusFilter = defineModel<'ALL' | 'true' | 'false'>('statusFilter', {
  required: true,
})

const yearId = useId()
const statusId = useId()
</script>

<template>
  <FloatingLabelField
    v-if="academicYears.length > 0"
    label="Tahun Ajaran"
    :for="yearId"
    :class="fullWidth ? 'w-full' : 'w-fit min-w-44 max-w-64'"
    floating
  >
    <Select v-model="yearFilter">
      <SelectTrigger
        :id="yearId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua</SelectItem>
        <SelectItem
          v-for="year in academicYears"
          :key="year.id"
          :value="year.id"
        >
          {{ year.name }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>

  <FloatingLabelField
    label="Status"
    :for="statusId"
    :class="fullWidth ? 'w-full' : 'w-fit min-w-28'"
    floating
  >
    <Select v-model="statusFilter">
      <SelectTrigger
        :id="statusId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua</SelectItem>
        <SelectItem value="true">Aktif</SelectItem>
        <SelectItem value="false">Nonaktif</SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>
</template>
