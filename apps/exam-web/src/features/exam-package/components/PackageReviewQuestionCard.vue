<script setup lang="ts">
import { useId } from 'vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import QuestionPreview from '@/features/exam-bank/components/QuestionPreview.vue'
import type { QuestionDetail } from '@/features/exam-bank/types'
import { markerLabel, markerVariant, type ExamPackageItemView } from '../types'

defineProps<{
  item: ExamPackageItemView
  question: QuestionDetail | undefined
  canReview: boolean
  note: string
}>()

const emit = defineEmits<{
  'update:note': [value: string]
}>()

const fieldId = useId()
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
      <CardTitle size="md">Soal {{ item.position }}</CardTitle>
      <Badge :variant="markerVariant(item.marker)">
        {{ markerLabel(item.marker) }}
      </Badge>
    </CardHeader>
    <CardContent class="flex flex-col gap-2 p-2">
      <QuestionPreview
        v-if="question"
        :type="question.type"
        :body-html="question.current.bodyHtml"
        :content="question.current.content"
        :points="question.current.points"
      />
      <p
        v-else
        class="text-control text-destructive"
        role="alert"
      >
        Soal ini tidak bisa dimuat.
      </p>
      <FloatingLabelField
        v-if="canReview"
        label="Catatan untuk soal ini"
        :for="`${fieldId}-${item.questionId}`"
        floating
      >
        <Textarea
          :id="`${fieldId}-${item.questionId}`"
          :model-value="note"
          maxlength="500"
          rows="2"
          @update:model-value="emit('update:note', String($event ?? ''))"
        />
      </FloatingLabelField>
    </CardContent>
  </Card>
</template>
