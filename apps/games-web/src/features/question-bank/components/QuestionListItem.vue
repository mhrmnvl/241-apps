<script setup lang="ts">
import { ArrowDown, ArrowUp, Image, Pencil, Trash2 } from '@lucide/vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import { Card, CardContent } from '@mts241alikhlash/ui/card'
import type { QuestionItem } from '../domain/types'

defineProps<{
  item: QuestionItem
  index: number
  total: number
}>()

const emit = defineEmits<{
  edit: [item: QuestionItem]
  delete: [id: string]
  move: [payload: { index: number; direction: -1 | 1 }]
}>()
</script>

<template>
  <Card data-testid="question-item">
    <CardContent>
      <div class="flex flex-wrap items-start justify-between gap-3">
        <div class="min-w-0 flex-1 space-y-2">
          <div class="flex flex-wrap items-center gap-2">
            <Badge variant="outline">#{{ index + 1 }}</Badge>
            <Badge variant="secondary">
              {{
                item.type === 'MULTIPLE_CHOICE'
                  ? 'Pilihan Ganda'
                  : 'Tanya-Jawab'
              }}
            </Badge>
            <Badge
              v-if="item.points !== undefined"
              variant="outline"
            >
              {{ item.points }} poin
            </Badge>
            <Badge
              v-if="item.imageDataUrl"
              variant="outline"
            >
              <Image class="size-3" />
              Gambar
            </Badge>
          </div>

          <p
            class="whitespace-pre-line font-medium leading-snug text-foreground"
          >
            {{ item.prompt }}
          </p>

          <div
            v-if="item.type === 'SHORT_ANSWER'"
            class="text-sm text-muted-foreground"
          >
            Kunci:
            <span class="font-semibold text-foreground">{{ item.answer }}</span>
          </div>

          <div
            v-else
            class="grid gap-1.5 text-sm sm:grid-cols-2"
          >
            <div
              v-for="opt in item.options"
              :key="opt.key"
              class="rounded border px-2 py-1"
              :class="
                opt.key === item.correctKey
                  ? 'border-primary bg-primary/10 font-semibold text-foreground'
                  : 'border-border text-muted-foreground'
              "
            >
              {{ opt.key }}. {{ opt.text }}
            </div>
          </div>
        </div>

        <div class="flex shrink-0 items-center gap-1">
          <Button
            type="button"
            variant="ghost"
            size="icon"
            :disabled="index === 0"
            aria-label="Naikkan urutan"
            @click="emit('move', { index, direction: -1 })"
          >
            <ArrowUp class="size-4" />
          </Button>
          <Button
            type="button"
            variant="ghost"
            size="icon"
            :disabled="index === total - 1"
            aria-label="Turunkan urutan"
            @click="emit('move', { index, direction: 1 })"
          >
            <ArrowDown class="size-4" />
          </Button>
          <Button
            type="button"
            variant="ghost"
            size="icon"
            aria-label="Ubah soal"
            @click="emit('edit', item)"
          >
            <Pencil class="size-4" />
          </Button>
          <Button
            type="button"
            variant="ghost"
            size="icon"
            aria-label="Hapus soal"
            @click="emit('delete', item.id)"
          >
            <Trash2 class="size-4 text-destructive" />
          </Button>
        </div>
      </div>
    </CardContent>
  </Card>
</template>
