<script setup lang="ts">
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Input } from '@mts241alikhlash/ui/input'
import { Label } from '@mts241alikhlash/ui/label'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
  type AcceptableValue,
} from '@mts241alikhlash/ui/select'
import QuestionEditor from '@/features/exam-bank/components/QuestionEditor.vue'
import QuestionPreview from '@/features/exam-bank/components/QuestionPreview.vue'
import {
  QUESTION_TYPES,
  typeLabel,
  type QuestionDraft,
} from '@/features/exam-bank/types'
import type { DraftCard } from '../types'

defineProps<{
  card: DraftCard
  activeIndex: number
}>()

const emit = defineEmits<{
  updateDraft: [next: QuestionDraft]
  changeType: [value: AcceptableValue]
  updatePoints: [value: string | number]
}>()
</script>

<template>
  <Card
    gap="none"
    class="min-w-0"
  >
    <CardHeader standard>
      <CardTitle size="md">Soal {{ activeIndex + 1 }}</CardTitle>
    </CardHeader>
    <CardContent class="flex flex-col gap-2 p-2">
      <QuestionEditor
        :model-value="card.draft"
        :type="card.type"
        @update:model-value="emit('updateDraft', $event)"
      >
        <template #soal-actions>
          <Label
            :for="`${card.key}-type`"
            class="text-muted-foreground"
          >
            Jenis
          </Label>
          <Select
            :model-value="card.type"
            @update:model-value="emit('changeType', $event)"
          >
            <SelectTrigger
              :id="`${card.key}-type`"
              :title="typeLabel(card.type)"
            >
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem
                v-for="option in QUESTION_TYPES"
                :key="option"
                :value="option"
              >
                {{ typeLabel(option) }}
              </SelectItem>
            </SelectContent>
          </Select>
        </template>
        <template #answer-actions>
          <Label
            :for="`${card.key}-points`"
            class="text-muted-foreground"
          >
            Poin
          </Label>
          <Input
            :id="`${card.key}-points`"
            :model-value="
              Number.isNaN(card.draft.points) ? '' : String(card.draft.points)
            "
            type="number"
            inputmode="decimal"
            min="0.25"
            max="100"
            step="0.25"
            class="h-[var(--control-h-sm,1.5rem)] w-14 appearance-none text-center [&::-webkit-inner-spin-button]:appearance-none [&::-webkit-outer-spin-button]:appearance-none"
            @update:model-value="emit('updatePoints', $event)"
          />
        </template>
      </QuestionEditor>

      <QuestionPreview
        :type="card.type"
        :body-html="card.draft.bodyHtml"
        :content="card.draft.content"
        :points="card.draft.points"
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
