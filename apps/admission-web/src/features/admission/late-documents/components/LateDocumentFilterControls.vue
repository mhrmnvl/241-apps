<script setup lang="ts">
import { STATUS_FILTER_LABELS } from './LateDocumentColumns'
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

defineProps<{
  lateTypes: DocumentTypeDto[]
  waves: WaveDto[]
}>()

const statusFilter = defineModel<LateDocumentStatusFilter>('statusFilter', {
  required: true,
})
const typeFilter = defineModel<string>('typeFilter', { required: true })
const waveFilter = defineModel<string>('waveFilter', { required: true })

const stateId = useId()
const typeId = useId()
const waveId = useId()
</script>

<template>
  <FloatingLabelField
    label="Status"
    :for="stateId"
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
          v-for="(label, value) in STATUS_FILTER_LABELS"
          :key="value"
          :value="value"
        >
          {{ label }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>

  <FloatingLabelField
    label="Jenis berkas"
    :for="typeId"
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
