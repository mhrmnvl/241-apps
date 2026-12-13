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

defineProps<{
  inline?: boolean
}>()

const activeStatus = defineModel<'ALL' | 'ACTIVE' | 'INACTIVE'>(
  'activeStatus',
  { required: true },
)

const statusSelectId = useId()
</script>

<template>
  <FloatingLabelField
    label="Status Rekening"
    :for="statusSelectId"
    :class="inline ? 'w-fit min-w-36' : undefined"
    floating
  >
    <Select
      v-model="activeStatus"
      data-testid="filter-savings-active-select"
    >
      <SelectTrigger
        :id="statusSelectId"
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
