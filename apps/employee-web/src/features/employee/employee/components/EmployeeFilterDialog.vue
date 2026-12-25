<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { EmployeeStatusFilter, PositionCategoryRef } from '../types'

defineProps<{
  open: boolean
  positionCategories: PositionCategoryRef[]
  positionCategoryId: string
  statusFilter: EmployeeStatusFilter
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  'update:positionCategoryId': [value: string]
  'update:statusFilter': [value: EmployeeStatusFilter]
  reset: []
}>()
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Filter Pegawai</DialogTitle>
        <DialogDescription>
          Saring daftar guru berdasarkan kategori dan status.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-4">
        <FloatingLabelField
          label="Kategori"
          for="employee-filter-category"
          floating
        >
          <Select
            :model-value="positionCategoryId || 'all'"
            @update:model-value="
              emit(
                'update:positionCategoryId',
                typeof $event === 'string' && $event !== 'all' ? $event : '',
              )
            "
          >
            <SelectTrigger
              id="employee-filter-category"
              class="w-full"
            >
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
        </FloatingLabelField>

        <FloatingLabelField
          label="Status"
          for="employee-filter-status"
          floating
        >
          <Select
            :model-value="statusFilter"
            @update:model-value="
              emit(
                'update:statusFilter',
                $event === 'active' || $event === 'inactive' ? $event : 'all',
              )
            "
          >
            <SelectTrigger
              id="employee-filter-status"
              class="w-full"
            >
              <SelectValue placeholder="Status" />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="all">Semua Status</SelectItem>
              <SelectItem value="active">Aktif</SelectItem>
              <SelectItem value="inactive">Nonaktif</SelectItem>
            </SelectContent>
          </Select>
        </FloatingLabelField>
      </DialogBody>

      <DialogFooter standard>
        <Button
          type="button"
          variant="outline"
          size="sm"
          @click="emit('reset')"
        >
          Atur Ulang
        </Button>
        <Button
          type="button"
          size="sm"
          @click="emit('update:open', false)"
        >
          Tutup
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
