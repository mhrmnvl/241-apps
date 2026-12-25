<script setup lang="ts">
import { computed, nextTick } from 'vue'
import { SearchInput, SelectFilter } from '@mts241alikhlash/ui'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { PromotionClassroom } from '../types'

const STATUS_OPTIONS = [
  { value: 'all', label: 'Semua Status' },
  { value: 'approved', label: 'Disetujui' },
  { value: 'declined', label: 'Ditolak' },
]

const props = defineProps<{
  uniqueClasses: string[]
  filterClass: string
  filterStatus: string
  searchQuery: string
  selectedCount: number
  bulkTargetOptions: PromotionClassroom[]
}>()

const emit = defineEmits<{
  'update:filterClass': [value: string]
  'update:filterStatus': [value: string]
  'update:searchQuery': [value: string]
  bulkApprove: []
  bulkDecline: []
  bulkTarget: [classroomId: string]
}>()

const classOptions = computed(() =>
  props.uniqueClasses.map((name) => ({ value: name, label: name })),
)

function handleBulkAction(value: string) {
  if (value === 'approve') emit('bulkApprove')
  if (value === 'decline') void nextTick(() => emit('bulkDecline'))
}
</script>

<template>
  <div class="flex flex-wrap items-end justify-between gap-2">
    <div class="flex flex-wrap items-end gap-2">
      <SelectFilter
        :model-value="filterClass"
        label="Kelas"
        placeholder="Pilih kelas"
        :options="classOptions"
        :disabled="uniqueClasses.length === 0"
        @update:model-value="emit('update:filterClass', $event)"
      />
      <SelectFilter
        :model-value="filterStatus"
        label="Status"
        :options="STATUS_OPTIONS"
        :disabled="!filterClass"
        @update:model-value="emit('update:filterStatus', $event)"
      />

      <template v-if="filterClass">
        <Select
          :model-value="undefined"
          :disabled="selectedCount === 0"
          @update:model-value="handleBulkAction(String($event))"
        >
          <SelectTrigger class="w-36">
            <SelectValue
              :placeholder="
                selectedCount > 0 ? `Aksi (${selectedCount})` : 'Aksi Massal'
              "
            />
          </SelectTrigger>
          <SelectContent>
            <SelectItem
              value="approve"
              class="text-success focus:text-success"
            >
              Setujui
            </SelectItem>
            <SelectItem
              value="decline"
              class="text-destructive focus:text-destructive"
            >
              Tolak
            </SelectItem>
          </SelectContent>
        </Select>

        <Select
          v-if="bulkTargetOptions.length > 0"
          :model-value="undefined"
          :disabled="selectedCount === 0"
          @update:model-value="emit('bulkTarget', String($event))"
        >
          <SelectTrigger class="w-40">
            <SelectValue :placeholder="`Pindahkan ${selectedCount} ke...`" />
          </SelectTrigger>
          <SelectContent>
            <SelectItem
              v-for="option in bulkTargetOptions"
              :key="option.id"
              :value="option.id"
            >
              {{ option.code }}
            </SelectItem>
          </SelectContent>
        </Select>
      </template>
    </div>

    <SearchInput
      :model-value="searchQuery"
      label="Cari siswa"
      :disabled="!filterClass"
      @update:model-value="emit('update:searchQuery', String($event ?? ''))"
    />
  </div>
</template>
