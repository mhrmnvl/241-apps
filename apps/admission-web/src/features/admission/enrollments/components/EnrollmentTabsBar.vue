<script setup lang="ts">
import { Badge } from '@mts241alikhlash/ui/badge'
import { Tabs, TabsList, TabsTrigger } from '@mts241alikhlash/ui/tabs'
import type { EnrollmentCountsDto, EnrollmentTab } from '../types'

defineProps<{
  modelValue: EnrollmentTab
  counts: EnrollmentCountsDto
}>()

const emit = defineEmits<{
  'update:modelValue': [value: EnrollmentTab]
}>()

function onTabChange(value: string | number): void {
  if (value === 'ready' || value === 'held' || value === 'done') {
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
      <TabsTrigger value="ready">
        Siap diproses
        <Badge
          variant="secondary"
          class="ml-1.5"
        >
          {{ counts.ready }}
        </Badge>
      </TabsTrigger>
      <TabsTrigger value="held">
        Tertahan
        <Badge
          variant="secondary"
          class="ml-1.5"
        >
          {{ counts.held }}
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
