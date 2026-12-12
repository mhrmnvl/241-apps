<script setup lang="ts">
import { computed } from 'vue'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Separator } from '@mts241alikhlash/ui/separator'
import type { InventoryMetadata } from '../../reference-data/types'
import { filterAssignableStatuses } from '../logic/unitHelpers'

const props = defineProps<{
  metadata: InventoryMetadata
  isEdit: boolean
  disabled: boolean
}>()

const assignableStatuses = computed(() =>
  filterAssignableStatuses(props.metadata.statuses),
)
</script>

<template>
  <div class="flex flex-col space-y-4 rounded-xl border bg-card p-4 text-sm">
    <h3 class="text-sm font-semibold">Informasi Aset</h3>
    <Separator />
    <div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
      <FloatingField
        v-slot="{ componentField }"
        name="name"
        label="Nama Aset"
        required
      >
        <FormControl>
          <Input
            v-bind="componentField"
            :disabled="disabled"
          />
        </FormControl>
      </FloatingField>

      <FloatingField
        v-slot="{ value, handleChange }"
        name="categoryId"
        label="Kategori"
        required
      >
        <Select
          :model-value="String(value ?? '')"
          :disabled="disabled"
          @update:model-value="handleChange"
        >
          <FormControl>
            <SelectTrigger class="w-full">
              <SelectValue placeholder="Pilih kategori aset" />
            </SelectTrigger>
          </FormControl>
          <SelectContent>
            <SelectItem
              v-for="cat in metadata.categories"
              :key="cat.id"
              :value="cat.id"
            >
              {{ cat.name }}
            </SelectItem>
          </SelectContent>
        </Select>
      </FloatingField>

      <FloatingField
        v-slot="{ componentField }"
        name="brand"
        label="Merek"
      >
        <FormControl>
          <Input
            v-bind="componentField"
            :disabled="disabled"
          />
        </FormControl>
      </FloatingField>

      <FloatingField
        v-slot="{ componentField }"
        name="model"
        label="Model / Tipe"
      >
        <FormControl>
          <Input
            v-bind="componentField"
            :disabled="disabled"
          />
        </FormControl>
      </FloatingField>

      <template v-if="!isEdit">
        <FloatingField
          v-slot="{ componentField }"
          name="quantity"
          label="Jumlah Unit"
          required
        >
          <FormControl>
            <Input
              v-bind="componentField"
              type="number"
              min="1"
              max="500"
              :disabled="disabled"
            />
          </FormControl>
        </FloatingField>

        <FloatingField
          v-slot="{ value, handleChange }"
          name="locationId"
          label="Lokasi"
          required
        >
          <Select
            :model-value="String(value ?? '')"
            :disabled="disabled"
            @update:model-value="handleChange"
          >
            <FormControl>
              <SelectTrigger class="w-full">
                <SelectValue placeholder="Pilih lokasi" />
              </SelectTrigger>
            </FormControl>
            <SelectContent>
              <SelectItem
                v-for="loc in metadata.locations"
                :key="loc.id"
                :value="loc.id"
              >
                {{ loc.name }}
              </SelectItem>
            </SelectContent>
          </Select>
        </FloatingField>

        <FloatingField
          v-slot="{ value, handleChange }"
          name="statusId"
          label="Status"
          required
        >
          <Select
            :model-value="String(value ?? '')"
            :disabled="disabled"
            @update:model-value="handleChange"
          >
            <FormControl>
              <SelectTrigger class="w-full">
                <SelectValue placeholder="Pilih status" />
              </SelectTrigger>
            </FormControl>
            <SelectContent>
              <SelectItem
                v-for="status in assignableStatuses"
                :key="status.id"
                :value="status.id"
              >
                {{ status.name }}
              </SelectItem>
            </SelectContent>
          </Select>
        </FloatingField>

        <FloatingField
          v-slot="{ value, handleChange }"
          name="conditionId"
          label="Kondisi"
          required
        >
          <Select
            :model-value="String(value ?? '')"
            :disabled="disabled"
            @update:model-value="handleChange"
          >
            <FormControl>
              <SelectTrigger class="w-full">
                <SelectValue placeholder="Pilih kondisi" />
              </SelectTrigger>
            </FormControl>
            <SelectContent>
              <SelectItem
                v-for="cond in metadata.conditions"
                :key="cond.id"
                :value="cond.id"
              >
                {{ cond.name }}
              </SelectItem>
            </SelectContent>
          </Select>
        </FloatingField>
      </template>
    </div>
  </div>
</template>
