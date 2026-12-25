<script setup lang="ts">
import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'

defineProps<{ label: string; side?: 'top' }>()

const size = defineModel<number>({ required: true })
</script>

<template>
  <Select
    :model-value="String(size)"
    @update:model-value="size = Number($event)"
  >
    <SelectTrigger
      class="h-[var(--control-h-md,2rem)] data-[size=default]:h-[var(--control-h-md,2rem)] w-fit justify-center px-2.5 [&>svg]:hidden"
    >
      <SelectValue :placeholder="String(size)" />
    </SelectTrigger>
    <SelectContent :side="side">
      <SelectItem
        v-for="option in PAGINATION.PAGE_SIZE_OPTIONS"
        :key="option"
        :value="String(option)"
      >
        {{ option }}
      </SelectItem>
    </SelectContent>
  </Select>
  <span class="text-xs text-muted-foreground whitespace-nowrap">{{
    label
  }}</span>
</template>
