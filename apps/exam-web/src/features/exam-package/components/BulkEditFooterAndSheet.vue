<script setup lang="ts">
import { ArrowLeft } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Sheet,
  SheetContent,
  SheetDescription,
  SheetHeader,
  SheetTitle,
} from '@mts241alikhlash/ui/sheet'
import type { EditCard } from '../types'
import DraftCardList from './DraftCardList.vue'

defineProps<{
  dirtyCount: number
  saving: boolean
  sheetOpen: boolean
  cards: EditCard[]
  activeIndex: number
  snippetOf: (card: EditCard) => string
}>()

const emit = defineEmits<{
  'update:sheetOpen': [value: boolean]
  back: []
  resetAll: []
  save: []
  select: [index: number]
}>()
</script>

<template>
  <div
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
      <Button
        v-if="dirtyCount > 0"
        variant="ghost"
        @click="emit('resetAll')"
      >
        Batalkan
      </Button>
    </div>
    <Button
      type="button"
      :disabled="saving || dirtyCount === 0"
      @click="emit('save')"
    >
      {{ saving ? 'Menyimpan…' : `Simpan ${dirtyCount} soal` }}
    </Button>
  </div>

  <Sheet
    :open="sheetOpen"
    @update:open="emit('update:sheetOpen', $event)"
  >
    <SheetContent
      side="bottom"
      class="max-h-[70vh]"
    >
      <SheetHeader>
        <SheetTitle>Daftar soal</SheetTitle>
        <SheetDescription>Pilih soal yang ingin disunting.</SheetDescription>
      </SheetHeader>
      <div class="max-h-[50vh] overflow-y-auto">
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
          @remove="() => undefined"
        />
      </div>
    </SheetContent>
  </Sheet>
</template>
