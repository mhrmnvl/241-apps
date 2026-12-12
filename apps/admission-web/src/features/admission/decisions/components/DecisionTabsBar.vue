<script setup lang="ts">
import { Badge } from '@mts241alikhlash/ui/badge'
import { Tabs, TabsList, TabsTrigger } from '@mts241alikhlash/ui/tabs'
import type { DecisionCountsDto, DecisionTab } from '../types'

defineProps<{
  modelValue: DecisionTab
  counts: DecisionCountsDto
}>()

const emit = defineEmits<{
  'update:modelValue': [value: DecisionTab]
}>()

function onTabChange(value: string | number): void {
  if (value === 'waiting' || value === 'accepted' || value === 'rejected') {
    emit('update:modelValue', value)
  }
}
</script>

<template>
  <Tabs
    :model-value="modelValue"
    @update:model-value="onTabChange"
  >
    <TabsList>
      <TabsTrigger value="waiting">
        Menunggu
        <Badge
          variant="secondary"
          class="ml-1.5"
        >
          {{ counts.waiting }}
        </Badge>
      </TabsTrigger>
      <TabsTrigger value="rejected">
        Ditolak
        <Badge
          variant="secondary"
          class="ml-1.5"
        >
          {{ counts.rejected }}
        </Badge>
      </TabsTrigger>
      <TabsTrigger value="accepted">
        Diterima
        <Badge
          variant="secondary"
          class="ml-1.5"
        >
          {{ counts.accepted }}
        </Badge>
      </TabsTrigger>
    </TabsList>
  </Tabs>
</template>
