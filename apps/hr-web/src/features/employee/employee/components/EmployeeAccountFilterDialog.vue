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
import type { Position } from '../../position/types'
import type { EmployeeStatusFilter, PositionCategoryRef } from '../types'

defineProps<{
  open: boolean
  positionCategories: PositionCategoryRef[]
  positions: Position[]
  categoryFilter: string
  positionFilter: string
  statusFilter: EmployeeStatusFilter
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  'update:categoryFilter': [value: string]
  'update:positionFilter': [value: string]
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
        <DialogTitle>Filter Akun Pegawai</DialogTitle>
        <DialogDescription>
          Saring daftar akun guru berdasarkan kategori, jabatan, dan status.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-4">
        <FloatingLabelField
          label="Kategori"
          for="employee-account-filter-category"
          floating
        >
          <Select
            :model-value="categoryFilter"
            @update:model-value="
              emit(
                'update:categoryFilter',
                typeof $event === 'string' ? $event : 'all',
              )
            "
          >
            <SelectTrigger
              id="employee-account-filter-category"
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
          label="Jabatan"
          for="employee-account-filter-position"
          floating
        >
          <Select
            :model-value="positionFilter"
            @update:model-value="
              emit(
                'update:positionFilter',
                typeof $event === 'string' ? $event : 'all',
              )
            "
          >
            <SelectTrigger
              id="employee-account-filter-position"
              class="w-full"
            >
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
        </FloatingLabelField>

        <FloatingLabelField
          label="Status"
          for="employee-account-filter-status"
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
              id="employee-account-filter-status"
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
