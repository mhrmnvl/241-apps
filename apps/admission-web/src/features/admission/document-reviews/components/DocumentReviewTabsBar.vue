<script setup lang="ts">
import { Badge } from '@mts241alikhlash/ui/badge'
import { Tabs, TabsList, TabsTrigger } from '@mts241alikhlash/ui/tabs'
import type { DocumentReviewCountsDto, DocumentReviewTab } from '../types'

defineProps<{
  modelValue: DocumentReviewTab
  counts: DocumentReviewCountsDto
}>()

const emit = defineEmits<{
  'update:modelValue': [value: DocumentReviewTab]
}>()

function onTabChange(value: string | number): void {
  if (value === 'waiting' || value === 'revision' || value === 'done') {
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
      <TabsTrigger value="revision">
        Perlu perbaikan
        <Badge
          variant="secondary"
          class="ml-1.5"
        >
          {{ counts.revision }}
        </Badge>
      </TabsTrigger>
      <TabsTrigger value="done">
        Selesai
        <Badge
          variant="secondary"
          class="ml-1.5"
        >
          {{ counts.done }}
        </Badge>
      </TabsTrigger>
    </TabsList>
  </Tabs>
</template>
