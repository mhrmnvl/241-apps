<script setup lang="ts">
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Input } from '@mts241alikhlash/ui/input'
import { Label } from '@mts241alikhlash/ui/label'
import QuestionEditor from '@/features/exam-bank/components/QuestionEditor.vue'
import QuestionPreview from '@/features/exam-bank/components/QuestionPreview.vue'
import { typeLabel, type QuestionDraft } from '@/features/exam-bank/types'
import type { EditCard } from '../types'

defineProps<{
  card: EditCard
  activeIndex: number
  total: number
  changed: boolean
}>()

const emit = defineEmits<{
  updateDraft: [next: QuestionDraft]
  updatePoints: [value: string | number]
}>()
</script>

<template>
  <Card
    gap="none"
    class="min-w-0"
  >
    <CardHeader
      standard
      class="px-2"
    >
      <CardTitle size="md">Soal {{ activeIndex + 1 }}</CardTitle>
      <span
        v-if="changed"
        class="text-control text-warning"
      >
        Belum disimpan
      </span>
    </CardHeader>
    <CardContent class="flex flex-col gap-2 p-2">
      <dl class="flex flex-wrap items-baseline gap-x-5 gap-y-1 text-control">
        <div class="flex items-baseline gap-1.5">
          <dt class="text-muted-foreground">Jenis</dt>
          <dd class="font-medium">{{ typeLabel(card.type) }}</dd>
        </div>
        <div class="flex items-baseline gap-1.5">
          <dt class="text-muted-foreground">Posisi</dt>
          <dd class="font-medium">{{ activeIndex + 1 }} dari {{ total }}</dd>
        </div>
      </dl>

      <QuestionEditor
        :model-value="{
          bodyHtml: card.bodyHtml,
          content: card.content,
          points: card.points,
        }"
        :type="card.type"
        @update:model-value="emit('updateDraft', $event)"
      >
        <template #answer-actions>
          <Label
            :for="`${card.key}-points`"
            class="text-muted-foreground"
          >
            Poin
          </Label>
          <Input
            :id="`${card.key}-points`"
            :model-value="Number.isNaN(card.points) ? '' : String(card.points)"
            type="number"
            inputmode="decimal"
            min="0.25"
            max="100"
            step="0.25"
            class="w-14 text-center"
            @update:model-value="emit('updatePoints', $event)"
          />
        </template>
      </QuestionEditor>

      <QuestionPreview
        :type="card.type"
        :body-html="card.bodyHtml"
        :content="card.content"
        :points="card.points"
      />

      <p
        v-if="card.error"
        class="text-control text-destructive"
        role="alert"
      >
        {{ card.error }}
      </p>
    </CardContent>
  </Card>
</template>
