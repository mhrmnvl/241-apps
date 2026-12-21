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
import type { RoomSlotPhase } from './roomOverviewColumns'

defineProps<{
  dayOptions: { key: string; label: string }[]
  roomOptions: { id: string; name: string }[]
  fullWidth?: boolean
}>()

const dayFilter = defineModel<string>('dayFilter', { required: true })
const roomFilter = defineModel<string>('roomFilter', { required: true })
const statusFilter = defineModel<'ALL' | RoomSlotPhase>('statusFilter', {
  required: true,
})
const fieldId = useId()
</script>

<template>
  <FloatingLabelField
    v-if="dayOptions.length > 0"
    label="Hari"
    :for="`${fieldId}-day`"
    :class="fullWidth ? 'w-full' : 'w-fit min-w-36'"
    floating
  >
    <Select v-model="dayFilter">
      <SelectTrigger
        :id="`${fieldId}-day`"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua</SelectItem>
        <SelectItem
          v-for="option in dayOptions"
          :key="option.key"
          :value="option.key"
        >
          {{ option.label }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>
  <FloatingLabelField
    v-if="roomOptions.length > 1"
    label="Ruangan"
    :for="`${fieldId}-room`"
    :class="fullWidth ? 'w-full' : 'w-fit min-w-44 max-w-64'"
    floating
  >
    <Select v-model="roomFilter">
      <SelectTrigger
        :id="`${fieldId}-room`"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua</SelectItem>
        <SelectItem
          v-for="option in roomOptions"
          :key="option.id"
          :value="option.id"
        >
          {{ option.name }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>
  <FloatingLabelField
    label="Status"
    :for="`${fieldId}-status`"
    :class="fullWidth ? 'w-full' : 'w-fit min-w-28'"
    floating
  >
    <Select v-model="statusFilter">
      <SelectTrigger
        :id="`${fieldId}-status`"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua</SelectItem>
        <SelectItem value="ACTIVE">Berlangsung</SelectItem>
        <SelectItem value="WAITING">Menunggu</SelectItem>
        <SelectItem value="FINISHED">Selesai</SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>
</template>
