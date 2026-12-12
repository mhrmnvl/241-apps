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
import { STATUS_LABELS } from '../../shared/constants'
import type { WaveSummaryDto } from '../../shared/types'

defineProps<{
  waves: WaveSummaryDto[]
}>()

const statusFilter = defineModel<string>('statusFilter', { required: true })
const waveFilter = defineModel<string>('waveFilter', { required: true })

const statusId = useId()
const waveId = useId()
</script>

<template>
  <FloatingLabelField
    label="Status"
    :for="statusId"
    class="w-44"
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
        <SelectItem
          v-for="(label, key) in STATUS_LABELS"
          :key="key"
          :value="key"
        >
          {{ label }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>

  <FloatingLabelField
    label="Gelombang"
    :for="waveId"
    class="w-44"
    floating
  >
    <Select v-model="waveFilter">
      <SelectTrigger
        :id="waveId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua</SelectItem>
        <SelectItem
          v-for="wave in waves"
          :key="wave.id"
          :value="wave.id"
        >
          {{ wave.name }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>
</template>
