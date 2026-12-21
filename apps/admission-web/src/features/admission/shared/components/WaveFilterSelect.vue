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
import type { WaveSummaryDto } from '../types'

withDefaults(
  defineProps<{
    waves: WaveSummaryDto[]
    fullWidth?: boolean
  }>(),
  { fullWidth: false },
)

const waveFilter = defineModel<string>({ required: true })
const waveId = useId()
</script>

<template>
  <FloatingLabelField
    label="Gelombang"
    :for="waveId"
    :class="fullWidth ? 'w-full' : 'w-fit min-w-44 max-w-64'"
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
