<script setup lang="ts">
import { DatePicker } from '@mts241alikhlash/ui'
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
import { Textarea } from '@mts241alikhlash/ui/textarea'
import type { InventoryMetadata } from '../../reference-data/types'
import { ASSET_NONE_FUNDING_VALUE } from '../schemas/assetSchemas'

defineProps<{
  metadata: InventoryMetadata
  disabled: boolean
}>()
</script>

<template>
  <div class="flex flex-col space-y-4 rounded-xl border bg-card p-4 text-sm">
    <h3 class="text-sm font-semibold">Perolehan & Catatan</h3>
    <Separator />
    <div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
      <FloatingField
        v-slot="{ value, handleChange }"
        name="purchaseDate"
        label="Tanggal Pembelian"
        required
      >
        <FormControl>
          <DatePicker
            :model-value="String(value ?? '')"
            :disabled="disabled"
            @update:model-value="handleChange($event ?? '')"
          />
        </FormControl>
      </FloatingField>

      <FloatingField
        v-slot="{ componentField }"
        name="purchasePrice"
        label="Harga Beli (Rp)"
        required
      >
        <FormControl>
          <Input
            v-bind="componentField"
            type="number"
            min="0"
            :disabled="disabled"
          />
        </FormControl>
      </FloatingField>
    </div>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="fundingSourceId"
      label="Sumber Dana"
    >
      <Select
        :model-value="String(value ?? ASSET_NONE_FUNDING_VALUE)"
        :disabled="disabled"
        @update:model-value="handleChange"
      >
        <FormControl>
          <SelectTrigger class="w-full">
            <SelectValue placeholder="Pilih sumber" />
          </SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem :value="ASSET_NONE_FUNDING_VALUE">
            Tidak ada sumber dana
          </SelectItem>
          <SelectItem
            v-for="fs in metadata.fundingSources"
            :key="fs.id"
            :value="fs.id"
          >
            {{ fs.name }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingField>

    <FloatingField
      v-slot="{ componentField }"
      name="notes"
      label="Catatan / Keterangan"
    >
      <FormControl>
        <Textarea
          v-bind="componentField"
          rows="4"
          :disabled="disabled"
        />
      </FormControl>
    </FloatingField>
  </div>
</template>
