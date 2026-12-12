<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import type { AcceptManySummary } from '../types'

defineProps<{
  manyResult: AcceptManySummary | null
  selectedCount: number
  showSelectionBar: boolean
  acting: boolean
}>()

const emit = defineEmits<{
  acceptMany: []
}>()
</script>

<template>
  <div
    v-if="manyResult"
    data-test="many-result"
    class="space-y-1 rounded-md border p-3 text-control"
  >
    <p class="font-medium">
      {{ manyResult.accepted }} diterima, {{ manyResult.skipped.length }}
      dilewati.
    </p>
    <ul
      v-if="manyResult.skipped.length"
      class="list-disc pl-5 text-xs text-muted-foreground"
    >
      <li
        v-for="item in manyResult.skipped"
        :key="`${item.name}-${item.reason}`"
      >
        {{ item.name }}: {{ item.reason }}
      </li>
    </ul>
  </div>

  <div
    v-if="showSelectionBar && selectedCount > 0"
    class="flex flex-wrap items-center justify-between gap-3 rounded-lg border bg-muted/20 p-3"
  >
    <span class="text-control font-medium"> {{ selectedCount }} dipilih </span>
    <Button
      data-test="accept-many-btn"
      :disabled="acting"
      @click="emit('acceptMany')"
    >
      Terima terpilih
    </Button>
  </div>
</template>
