<script setup lang="ts">
import { nextTick } from 'vue'
import { Filter } from '@lucide/vue'
import { SearchInput } from '@mts241alikhlash/ui'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { PromotionClassroom } from '../types'

defineProps<{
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

function handleBulkAction(value: string) {
  if (value === 'approve') emit('bulkApprove')
  if (value === 'decline') void nextTick(() => emit('bulkDecline'))
}
</script>

<template>
  <div class="space-y-4">
    <div class="flex flex-wrap items-center gap-2">
      <Select
        :model-value="filterClass"
        :disabled="uniqueClasses.length === 0"
        @update:model-value="emit('update:filterClass', String($event))"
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
            class="text-xs"
          >
            {{ cls }}
          </SelectItem>
        </SelectContent>
      </Select>

      <Select
        :model-value="filterStatus"
        :disabled="!filterClass"
        @update:model-value="emit('update:filterStatus', String($event))"
      >
        <SelectTrigger class="w-32 bg-background">
          <SelectValue placeholder="Semua Status" />
        </SelectTrigger>
        <SelectContent>
          <SelectItem
            value="all"
            class="text-xs"
          >
            Semua Status
          </SelectItem>
          <SelectItem
            value="approved"
            class="text-xs"
          >
            Disetujui
          </SelectItem>
          <SelectItem
            value="declined"
            class="text-xs"
          >
            Ditolak
          </SelectItem>
        </SelectContent>
      </Select>

      <template v-if="filterClass">
        <Select
          :model-value="undefined"
          :disabled="selectedCount === 0"
          @update:model-value="handleBulkAction(String($event))"
        >
          <SelectTrigger class="w-36 bg-background">
            <SelectValue
              :placeholder="
                selectedCount > 0 ? `Aksi (${selectedCount})` : 'Aksi Massal'
              "
            />
          </SelectTrigger>
          <SelectContent>
            <SelectItem
              value="approve"
              class="text-xs text-success focus:text-success"
            >
              Setujui
            </SelectItem>
            <SelectItem
              value="decline"
              class="text-xs text-destructive focus:text-destructive"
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
          <SelectTrigger class="w-40 bg-background">
            <SelectValue :placeholder="`Pindahkan ${selectedCount} ke...`" />
          </SelectTrigger>
          <SelectContent>
            <SelectItem
              v-for="option in bulkTargetOptions"
              :key="option.id"
              :value="option.id"
              class="text-xs"
            >
              {{ option.code }}
            </SelectItem>
          </SelectContent>
        </Select>
      </template>
    </div>

    <div class="flex w-full items-center justify-end">
      <SearchInput
        :model-value="searchQuery"
        label="Cari siswa"
        :disabled="!filterClass"
        @update:model-value="emit('update:searchQuery', String($event ?? ''))"
      />
    </div>
  </div>
</template>
