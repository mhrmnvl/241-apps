<script setup lang="ts">
import type { AcceptableValue } from '@mts241alikhlash/ui/select'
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
import { Label } from '@mts241alikhlash/ui/label'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { InventoryMetadata } from '../../reference-data/types'

defineProps<{
  open: boolean
  metadata: InventoryMetadata
  categoryId: string
  locationId: string
  statusId: string
  conditionId: string
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  'update:categoryId': [value: string]
  'update:locationId': [value: string]
  'update:statusId': [value: string]
  'update:conditionId': [value: string]
  reset: []
}>()

function asFilterValue(value: AcceptableValue): string {
  return typeof value === 'string' ? value : 'all'
}
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Filter Daftar Aset</DialogTitle>
        <DialogDescription>
          Saring aset berdasarkan kategori, lokasi, status, atau kondisi.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-4">
        <div class="space-y-2">
          <Label>Kategori</Label>
          <Select
            :model-value="categoryId"
            @update:model-value="
              emit('update:categoryId', asFilterValue($event))
            "
          >
            <SelectTrigger class="w-full">
              <SelectValue placeholder="Semua Kategori" />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="all">Semua Kategori</SelectItem>
              <SelectItem
                v-for="cat in metadata.categories"
                :key="cat.id"
                :value="cat.id"
              >
                {{ cat.name }}
              </SelectItem>
            </SelectContent>
          </Select>
        </div>

        <div class="space-y-2">
          <Label>Lokasi</Label>
          <Select
            :model-value="locationId"
            @update:model-value="
              emit('update:locationId', asFilterValue($event))
            "
          >
            <SelectTrigger class="w-full">
              <SelectValue placeholder="Semua Lokasi" />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="all">Semua Lokasi</SelectItem>
              <SelectItem
                v-for="loc in metadata.locations"
                :key="loc.id"
                :value="loc.id"
              >
                {{ loc.name }}
              </SelectItem>
            </SelectContent>
          </Select>
        </div>

        <div class="space-y-2">
          <Label>Status</Label>
          <Select
            :model-value="statusId"
            @update:model-value="emit('update:statusId', asFilterValue($event))"
          >
            <SelectTrigger class="w-full">
              <SelectValue placeholder="Semua Status" />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="all">Semua Status</SelectItem>
              <SelectItem
                v-for="status in metadata.statuses"
                :key="status.id"
                :value="status.id"
              >
                {{ status.name }}
              </SelectItem>
            </SelectContent>
          </Select>
        </div>

        <div class="space-y-2">
          <Label>Kondisi</Label>
          <Select
            :model-value="conditionId"
            @update:model-value="
              emit('update:conditionId', asFilterValue($event))
            "
          >
            <SelectTrigger class="w-full">
              <SelectValue placeholder="Semua Kondisi" />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="all">Semua Kondisi</SelectItem>
              <SelectItem
                v-for="cond in metadata.conditions"
                :key="cond.id"
                :value="cond.id"
              >
                {{ cond.name }}
              </SelectItem>
            </SelectContent>
          </Select>
        </div>
      </DialogBody>

      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          type="button"
          variant="outline"
          @click="emit('reset')"
        >
          Atur Ulang Filter
        </Button>
        <Button
          type="button"
          @click="emit('update:open', false)"
        >
          Terapkan
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
