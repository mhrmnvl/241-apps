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
import type { FeeTypeItem } from '../../shared/types'

defineProps<{
  feeTypes: FeeTypeItem[]
  inline?: boolean
}>()

const feeTypeFilter = defineModel<string>('feeTypeFilter', { required: true })
const statusFilter = defineModel<'ALL' | 'ACTIVE' | 'INACTIVE'>(
  'statusFilter',
  { required: true },
)

const feeTypeFilterId = useId()
const statusFilterId = useId()
</script>

<template>
  <FloatingLabelField
    label="Jenis Biaya"
    :for="feeTypeFilterId"
    :class="inline ? 'w-fit min-w-40' : undefined"
    floating
  >
    <Select v-model="feeTypeFilter">
      <SelectTrigger
        :id="feeTypeFilterId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua</SelectItem>
        <SelectItem
          v-for="ft in feeTypes"
          :key="ft.id"
          :value="ft.id"
        >
          {{ ft.name }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>

  <FloatingLabelField
    label="Status"
    :for="statusFilterId"
    :class="inline ? 'w-fit min-w-28' : undefined"
    floating
  >
    <Select v-model="statusFilter">
      <SelectTrigger
        :id="statusFilterId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua</SelectItem>
        <SelectItem value="ACTIVE">Aktif</SelectItem>
        <SelectItem value="INACTIVE">Nonaktif</SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>
</template>
