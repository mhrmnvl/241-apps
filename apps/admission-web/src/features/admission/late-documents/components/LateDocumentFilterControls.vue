<script setup lang="ts">
import { STATUS_LABELS } from './LateDocumentColumns'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { useId } from 'vue'
import type { DocumentTypeDto } from '../../document-types/types'
import type { WaveDto } from '../../waves/types'
import type { LateDocumentStatusFilter } from '../types'

withDefaults(
  defineProps<{
    lateTypes: DocumentTypeDto[]
    waves: WaveDto[]
    fullWidth?: boolean
  }>(),
  { fullWidth: false },
)

const statusFilter = defineModel<LateDocumentStatusFilter>('statusFilter', {
  required: true,
})
const typeFilter = defineModel<string>('typeFilter', { required: true })
const waveFilter = defineModel<string>('waveFilter', { required: true })

const stateId = useId()
const typeId = useId()
const waveId = useId()

const STATUS_FILTERS: { value: LateDocumentStatusFilter; label: string }[] = [
  { value: 'OPEN', label: 'Belum lengkap' },
  { value: 'MISSING', label: STATUS_LABELS.MISSING },
  { value: 'PENDING', label: STATUS_LABELS.PENDING },
  { value: 'REJECTED', label: STATUS_LABELS.REJECTED },
  { value: 'APPROVED', label: STATUS_LABELS.APPROVED },
]
</script>

<template>
  <FloatingLabelField
    label="Status"
    :for="stateId"
    :class="fullWidth ? 'w-full' : 'w-fit min-w-36'"
    floating
  >
    <Select v-model="statusFilter">
      <SelectTrigger
        :id="stateId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem
          v-for="item in STATUS_FILTERS"
          :key="item.value"
          :value="item.value"
        >
          {{ item.label }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>

  <FloatingLabelField
    label="Jenis berkas"
    :for="typeId"
    :class="fullWidth ? 'w-full' : 'w-fit min-w-44 max-w-64'"
    floating
  >
    <Select v-model="typeFilter">
      <SelectTrigger
        :id="typeId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua</SelectItem>
        <SelectItem
          v-for="docType in lateTypes"
          :key="docType.id"
          :value="docType.id"
        >
          {{ docType.name }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>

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
