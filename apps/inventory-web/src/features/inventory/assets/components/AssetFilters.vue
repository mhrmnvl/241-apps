<script setup lang="ts">
import { computed } from 'vue'
import { SelectFilter } from '@mts241alikhlash/ui'
import type { InventoryMetadata } from '../../reference-data/types'

const props = defineProps<{ metadata: InventoryMetadata }>()

const categoryId = defineModel<string>('categoryId', { required: true })
const locationId = defineModel<string>('locationId', { required: true })
const statusId = defineModel<string>('statusId', { required: true })
const conditionId = defineModel<string>('conditionId', { required: true })

function toOptions(allLabel: string, items: { id: string; name: string }[]) {
  return [
    { value: 'all', label: allLabel },
    ...items.map(({ id, name }) => ({ value: id, label: name })),
  ]
}

const options = computed(() => ({
  categories: toOptions('Semua Kategori', props.metadata.categories),
  locations: toOptions('Semua Lokasi', props.metadata.locations),
  statuses: toOptions('Semua Status', props.metadata.statuses),
  conditions: toOptions('Semua Kondisi', props.metadata.conditions),
}))
</script>

<template>
  <SelectFilter
    v-model="categoryId"
    label="Kategori"
    :options="options.categories"
    class="min-w-32"
  />
  <SelectFilter
    v-model="locationId"
    label="Lokasi"
    :options="options.locations"
    class="min-w-32"
  />
  <SelectFilter
    v-model="statusId"
    label="Status"
    :options="options.statuses"
    class="min-w-32"
  />
  <SelectFilter
    v-model="conditionId"
    label="Kondisi"
    :options="options.conditions"
    class="min-w-32"
  />
</template>
