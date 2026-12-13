<script setup lang="ts">
import { ChevronDown } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Collapsible,
  CollapsibleContent,
  CollapsibleTrigger,
} from '@mts241alikhlash/ui/collapsible'
import type { PackageReview } from '../types'

defineProps<{
  reviews: PackageReview[]
}>()

function actionLabel(action: PackageReview['action']): string {
  if (action === 'SUBMIT') return 'Diajukan'
  if (action === 'APPROVE') return 'Disetujui'
  return 'Dikembalikan'
}
</script>

<template>
  <Collapsible
    v-if="reviews.length > 0"
    class="text-control"
  >
    <CollapsibleTrigger as-child>
      <Button
        variant="ghost"
        size="sm"
        class="w-full justify-between px-2"
      >
        Riwayat tinjauan
        <ChevronDown class="size-3" />
      </Button>
    </CollapsibleTrigger>
    <CollapsibleContent>
      <ul class="mt-2 space-y-1 px-2">
        <li
          v-for="review in reviews"
          :key="review.id"
        >
          {{ actionLabel(review.action) }} ·
          {{ new Date(review.createdAt).toLocaleString('id-ID') }}
          <span v-if="review.note"> · {{ review.note }}</span>
        </li>
      </ul>
    </CollapsibleContent>
  </Collapsible>
</template>
