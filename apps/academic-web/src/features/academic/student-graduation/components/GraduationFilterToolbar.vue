<script setup lang="ts">
import { Filter } from '@lucide/vue'
import { SearchInput } from '@mts241alikhlash/ui'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
  type AcceptableValue,
} from '@mts241alikhlash/ui/select'

defineProps<{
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

function asStr(val: AcceptableValue): string {
  return typeof val === 'string' ? val : ''
}
</script>

<template>
  <div class="flex flex-wrap items-center justify-between gap-2">
    <div class="flex flex-wrap items-center gap-2">
      <Select
        :model-value="filterClass"
        :disabled="uniqueClasses.length === 0"
        @update:model-value="(val) => emit('update:filterClass', asStr(val))"
      >
        <SelectTrigger class="w-36 bg-background">
          <Filter class="mr-1 size-3 text-muted-foreground" />
          <SelectValue placeholder="Pilih Kelas..." />
        </SelectTrigger>
        <SelectContent>
          <SelectItem
            v-for="cls in uniqueClasses"
            :key="cls"
            :value="cls"
          >
            {{ cls }}
          </SelectItem>
        </SelectContent>
      </Select>

      <Select
        :model-value="filterStatus"
        :disabled="!filterClass"
        @update:model-value="(val) => emit('update:filterStatus', asStr(val))"
      >
        <SelectTrigger class="w-36 bg-background">
          <SelectValue placeholder="Semua Status" />
        </SelectTrigger>
        <SelectContent>
          <SelectItem value="all">Semua Status</SelectItem>
          <SelectItem value="approved">Lulus</SelectItem>
          <SelectItem value="declined">Tidak Lulus</SelectItem>
        </SelectContent>
      </Select>

      <Select
        v-if="filterClass && canCreate"
        :model-value="undefined"
        :disabled="selectedCount === 0"
        @update:model-value="(val) => emit('bulkAction', String(val))"
      >
        <SelectTrigger class="w-36 bg-background">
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
