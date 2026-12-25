<script setup lang="ts">
import { computed } from 'vue'
import { SearchInput, SelectFilter } from '@mts241alikhlash/ui'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'

const STATUS_OPTIONS = [
  { value: 'all', label: 'Semua Status' },
  { value: 'approved', label: 'Lulus' },
  { value: 'declined', label: 'Tidak Lulus' },
]

const props = defineProps<{
  uniqueClasses: string[]
  filterClass: string
  filterStatus: string
  searchQuery: string
  selectedCount: number
  canCreate: boolean
}>()

const emit = defineEmits<{
  'update:filterClass': [value: string]
  'update:filterStatus': [value: string]
  'update:searchQuery': [value: string]
  bulkAction: [action: string]
}>()

const classOptions = computed(() =>
  props.uniqueClasses.map((name) => ({ value: name, label: name })),
)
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

      <Select
        v-if="filterClass && canCreate"
        :model-value="undefined"
        :disabled="selectedCount === 0"
        @update:model-value="(val) => emit('bulkAction', String(val))"
      >
        <SelectTrigger class="w-36">
          <SelectValue
            :placeholder="
              selectedCount > 0 ? `Aksi (${selectedCount})` : 'Aksi Massal'
            "
          />
        </SelectTrigger>
        <SelectContent>
          <SelectItem value="approve">Luluskan</SelectItem>
          <SelectItem value="decline">Tolak</SelectItem>
        </SelectContent>
      </Select>
    </div>

    <SearchInput
      :model-value="searchQuery"
      label="Cari siswa"
      :disabled="!filterClass"
      @update:model-value="(val) => emit('update:searchQuery', String(val))"
    />
  </div>
</template>
