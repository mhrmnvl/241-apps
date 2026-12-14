<script setup lang="ts">
import { useId } from 'vue'
import { DatePicker } from '@mts241alikhlash/ui'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'

defineProps<{
  inline?: boolean
}>()

const asOfDate = defineModel<string>('asOfDate', { required: true })
const activeStatus = defineModel<'ALL' | 'ACTIVE' | 'INACTIVE'>(
  'activeStatus',
  { required: true },
)

const asOfId = useId()
const statusId = useId()
</script>

<template>
  <FloatingLabelField
    label="Per Tanggal"
    :for="asOfId"
    :class="inline ? 'w-fit min-w-40' : undefined"
    floating
  >
    <DatePicker
      :id="asOfId"
      v-model="asOfDate"
      allow-future-dates
    />
  </FloatingLabelField>

  <FloatingLabelField
    label="Status Rekening"
    :for="statusId"
    :class="inline ? 'w-fit min-w-36' : undefined"
    floating
  >
    <Select
      v-model="activeStatus"
      data-testid="savings-recap-status-filter"
    >
      <SelectTrigger
        :id="statusId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua Status</SelectItem>
        <SelectItem value="ACTIVE">Aktif</SelectItem>
        <SelectItem value="INACTIVE">Nonaktif</SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>
</template>
