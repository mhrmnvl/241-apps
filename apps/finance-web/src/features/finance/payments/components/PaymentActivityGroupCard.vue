<script setup lang="ts">
import {
  formatDate,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import { FormattedNumberInput } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import type { PayableActivityGroup } from '../utils/activityGroup'

defineProps<{
  group: PayableActivityGroup
  allocations: Readonly<Record<string, number>>
  itemErrors: Readonly<Record<string, string>>
  disabled?: boolean
}>()

const emit = defineEmits<{
  fillGroup: [group: PayableActivityGroup]
  setAllocation: [
    payload: { itemId: string; value: string | number | null | undefined },
  ]
}>()
</script>

<template>
  <div
    class="space-y-2 rounded-md border p-3"
    :data-testid="`activity-group-${group.key}`"
  >
    <div class="flex flex-wrap items-center justify-between gap-2">
      <div>
        <p class="font-medium text-foreground">{{ group.label }}</p>
        <p class="text-control text-muted-foreground tabular-nums">
          {{ group.entries.length }} item · Sisa
          {{ formatRupiah(group.totalRemaining) }}
        </p>
      </div>
      <Button
        type="button"
        variant="outline"
        size="xs"
        :disabled="disabled"
        :data-testid="`fill-group-${group.key}`"
        @click="emit('fillGroup', group)"
      >
        Bayar Penuh
      </Button>
    </div>

    <div class="divide-y divide-border">
      <div
        v-for="entry in group.entries"
        :key="entry.item.id"
        class="grid items-center gap-2 py-2 first:pt-1 last:pb-0 sm:grid-cols-[1fr_13rem]"
      >
        <div class="min-w-0">
          <div class="flex flex-wrap items-center gap-1.5">
            <p class="font-medium text-foreground">
              {{ entry.item.description }}
            </p>
            <Badge
              variant="outline"
              class="text-xs tabular-nums"
            >
              {{ entry.bill.billNumber }}
            </Badge>
          </div>
          <p class="text-control text-muted-foreground tabular-nums">
            Terbit {{ formatDate(entry.bill.issueDate) }} · Sisa:
            {{ formatRupiah(entry.item.remainingAmount) }}
          </p>
          <p
            v-if="itemErrors[entry.item.id]"
            role="alert"
            class="text-control text-destructive"
            :data-testid="`alloc-error-${entry.item.id}`"
          >
            {{ itemErrors[entry.item.id] }}
          </p>
        </div>
        <div>
          <label
            :for="`alloc-input-${entry.item.id}`"
            class="sr-only"
          >
            Alokasi {{ entry.item.description }}
          </label>
          <FormattedNumberInput
            :id="`alloc-input-${entry.item.id}`"
            :model-value="allocations[entry.item.id] ?? 0"
            prefix="Rp "
            thousands
            numeric
            :disabled="disabled"
            :data-testid="`alloc-input-${entry.item.id}`"
            @update:model-value="
              (val) =>
                emit('setAllocation', { itemId: entry.item.id, value: val })
            "
          />
        </div>
      </div>
    </div>
  </div>
</template>
