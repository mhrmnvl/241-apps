<script setup lang="ts">
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  Item,
  ItemActions,
  ItemContent,
  ItemGroup,
} from '@mts241alikhlash/ui/item'
import { ScrollArea } from '@mts241alikhlash/ui/scroll-area'
import { typeCode, typeLabel } from '@/features/exam-bank/types'
import type { ExamPackageItemView } from '../types'

defineProps<{
  items: ExamPackageItemView[]
  activeIndex: number
}>()

const emit = defineEmits<{
  select: [index: number]
}>()
</script>

<template>
  <Card
    gap="none"
    class="hidden min-w-0 lg:flex"
  >
    <CardHeader
      standard
      class="px-2"
    >
      <CardTitle size="md">Daftar soal</CardTitle>
    </CardHeader>
    <CardContent variant="flush">
      <ScrollArea
        class="[&_[data-slot=scroll-area-scrollbar]]:w-1.5 [&_[data-slot=scroll-area-viewport]]:max-h-[60vh]"
      >
        <ItemGroup class="gap-0">
          <Item
            v-for="(item, index) in items"
            :key="item.questionId"
            class="min-w-0 flex-nowrap gap-1 rounded-none border-0 px-2 py-1 hover:bg-muted"
            :class="index === activeIndex ? 'bg-muted' : undefined"
          >
            <ItemContent class="min-w-0">
              <button
                type="button"
                class="flex w-full min-w-0 items-center gap-2 text-left"
                :aria-current="index === activeIndex ? 'true' : undefined"
                @click="emit('select', index)"
              >
                <span
                  class="w-4 shrink-0 text-right text-control text-muted-foreground"
                >
                  {{ item.position }}
                </span>
                <span class="min-w-0 flex-1 truncate text-control">
                  {{ item.summary }}
                </span>
              </button>
            </ItemContent>
            <ItemActions class="shrink-0">
              <Badge
                variant="outline"
                class="w-9 shrink-0 justify-center"
                :title="typeLabel(item.type)"
              >
                {{ typeCode(item.type) }}
              </Badge>
            </ItemActions>
          </Item>
        </ItemGroup>
      </ScrollArea>
    </CardContent>
  </Card>
</template>
