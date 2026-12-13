<script setup lang="ts">
import { ArrowLeft, ChevronDown } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { Progress } from '@mts241alikhlash/ui/progress'
import { Separator } from '@mts241alikhlash/ui/separator'
import {
  Sheet,
  SheetContent,
  SheetDescription,
  SheetHeader,
  SheetTitle,
} from '@mts241alikhlash/ui/sheet'
import type { DraftCard } from '../types'
import DraftCardList from './DraftCardList.vue'

defineProps<{
  showBar: boolean
  hasActiveCard: boolean
  cards: DraftCard[]
  validCount: number
  activeIndex: number
  saving: boolean
  sheetOpen: boolean
  snippetOf: (card: DraftCard) => string
}>()

const emit = defineEmits<{
  'update:sheetOpen': [value: boolean]
  back: []
  save: []
  select: [index: number]
  remove: [index: number]
}>()
</script>

<template>
  <div
    v-if="showBar"
    class="mt-2 flex min-h-[var(--control-h-lg,2.25rem)] shrink-0 flex-wrap items-center justify-between gap-2 rounded-lg border border-border bg-card/85 px-3 py-1 shadow-xs backdrop-blur-md"
  >
    <div class="flex flex-wrap items-center gap-2">
      <Button
        variant="ghost"
        @click="emit('back')"
      >
        <ArrowLeft class="size-4" />
        Kembali
      </Button>
      <div
        v-if="hasActiveCard"
        class="flex items-center gap-2 lg:hidden"
      >
        <Button
          variant="outline"
          size="sm"
          class="min-w-0"
          @click="emit('update:sheetOpen', true)"
        >
          <span class="truncate">
            Soal {{ activeIndex + 1 }} dari {{ cards.length }}
          </span>
          <ChevronDown class="ml-1 size-3 shrink-0" />
        </Button>
      </div>
    </div>
    <Button
      type="button"
      :disabled="saving"
      @click="emit('save')"
    >
      {{ saving ? 'Menyimpan…' : `Simpan ${cards.length} soal` }}
    </Button>
  </div>

  <Sheet
    :open="sheetOpen"
    @update:open="emit('update:sheetOpen', $event)"
  >
    <SheetContent
      side="bottom"
      class="flex max-h-[80vh] flex-col gap-0"
    >
      <SheetHeader class="gap-2 p-3">
        <SheetTitle>Daftar soal</SheetTitle>
        <SheetDescription class="sr-only">
          Pilih soal yang ingin diedit
        </SheetDescription>
        <Progress
          :model-value="
            cards.length === 0 ? 0 : (validCount / cards.length) * 100
          "
        />
      </SheetHeader>
      <Separator />
      <div class="min-h-0 flex-1 overflow-auto">
        <DraftCardList
          :cards="cards"
          :active-index="activeIndex"
          :snippet-of="snippetOf"
          @select="
            (index) => {
              emit('select', index)
              emit('update:sheetOpen', false)
            }
          "
          @remove="emit('remove', $event)"
        />
      </div>
    </SheetContent>
  </Sheet>
</template>
