<script setup lang="ts">
import { Filter } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { Position } from '../../position/types'
import type { EmployeeStatusFilter, PositionCategoryRef } from '../types'

defineProps<{
  positionCategories: PositionCategoryRef[]
  positions: Position[]
  categoryFilter: string
  positionFilter: string
  statusFilter: EmployeeStatusFilter
  activeFiltersCount: number
}>()

const emit = defineEmits<{
  'update:categoryFilter': [value: string]
  'update:positionFilter': [value: string]
  'update:statusFilter': [value: EmployeeStatusFilter]
  openFilterDialog: []
}>()
</script>

<template>
  <div class="mb-4">
    <div class="hidden gap-3 lg:flex lg:flex-row lg:items-center">
      <Select
        :model-value="categoryFilter"
        @update:model-value="
          emit(
            'update:categoryFilter',
            typeof $event === 'string' ? $event : 'all',
          )
        "
      >
        <SelectTrigger class="w-full gap-2 px-3 lg:w-fit lg:min-w-[150px]">
          <SelectValue placeholder="Semua Kategori" />
        </SelectTrigger>
        <SelectContent>
          <SelectItem value="all">Semua Kategori</SelectItem>
          <SelectItem
            v-for="cat in positionCategories"
            :key="cat.id"
            :value="cat.id"
          >
            {{ cat.name }}
          </SelectItem>
        </SelectContent>
      </Select>

      <Select
        :model-value="positionFilter"
        @update:model-value="
          emit(
            'update:positionFilter',
            typeof $event === 'string' ? $event : 'all',
          )
        "
      >
        <SelectTrigger class="w-full gap-2 px-3 lg:w-fit lg:min-w-[150px]">
          <SelectValue placeholder="Semua Jabatan" />
        </SelectTrigger>
        <SelectContent>
          <SelectItem value="all">Semua Jabatan</SelectItem>
          <SelectItem
            v-for="pos in positions"
            :key="pos.id"
            :value="pos.id"
          >
            {{ pos.name }}
          </SelectItem>
        </SelectContent>
      </Select>

      <Select
        :model-value="statusFilter"
        @update:model-value="
          emit(
            'update:statusFilter',
            $event === 'active' || $event === 'inactive' ? $event : 'all',
          )
        "
      >
        <SelectTrigger class="w-full gap-2 px-3 lg:w-fit lg:min-w-[140px]">
          <SelectValue placeholder="Status" />
        </SelectTrigger>
        <SelectContent>
          <SelectItem value="all">Semua Status</SelectItem>
          <SelectItem value="active">Aktif</SelectItem>
          <SelectItem value="inactive">Nonaktif</SelectItem>
        </SelectContent>
      </Select>
    </div>

    <div class="flex flex-col gap-3 lg:hidden">
      <Button
        type="button"
        variant="outline"
        class="relative w-full justify-center"
        @click="emit('openFilterDialog')"
      >
        <Filter class="size-4" />
        Filter Pegawai
        <span
          v-if="activeFiltersCount > 0"
          class="absolute -right-1.5 -top-1.5 flex h-4 w-4 items-center justify-center rounded-full bg-primary text-xs font-medium text-primary-foreground"
        >
          {{ activeFiltersCount }}
        </span>
      </Button>
    </div>
  </div>
</template>
