<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import type { AnswerPayload, Choice, PaperQuestion } from '../types'
import ExamQuestionAnswerInput from './ExamQuestionAnswerInput.vue'
import SessionQuestionHtml from './SessionQuestionHtml.vue'

defineProps<{
  question: PaperQuestion
  answer?: AnswerPayload
  index: number
  sessionId: string
  wide: boolean
  statusText: string
  syncPendingCount: number
  syncSummaryLabel: string
  isDoubtful: boolean
  isLast: boolean
  submitting: boolean
  controlsLocked: boolean
  canSubmit: boolean
  nextLabel: string
}>()

const emit = defineEmits<{
  choose: [payload: AnswerPayload]
  toggleMulti: [key: Choice['key']]
  toggleDoubtful: []
  prev: []
  next: []
}>()
</script>

<template>
  <Card
    gap="none"
    class="flex min-h-0 flex-col md:max-w-[46rem]"
    :class="wide ? 'overflow-hidden' : 'shrink-0 overflow-visible'"
  >
    <CardHeader standard>
      <CardTitle size="md">Soal {{ index + 1 }}</CardTitle>
      <span
        v-if="wide"
        class="text-control text-muted-foreground"
      >
        {{ statusText }}
      </span>
      <span
        v-else
        class="min-w-0 truncate rounded-md border px-2 py-0.5 text-xs font-medium"
        :class="
          syncPendingCount === 0
            ? 'border-success text-success'
            : 'border-warning text-warning'
        "
      >
        {{ syncSummaryLabel }}
      </span>
    </CardHeader>

    <CardContent variant="standard">
      <SessionQuestionHtml
        :html="question.bodyHtml"
        :session-id="sessionId"
      />
    </CardContent>

    <div
      v-if="!wide"
      class="border-t border-border bg-foreground/[0.03] px-4 py-2 text-sm font-semibold"
    >
      Jawaban
    </div>

    <CardContent
      variant="standard"
      class="space-y-2 border-t border-border"
    >
      <ExamQuestionAnswerInput
        :question="question"
        :answer="answer"
        :session-id="sessionId"
        :controls-locked="controlsLocked"
        @choose="emit('choose', $event)"
        @toggle-multi="emit('toggleMulti', $event)"
      />
    </CardContent>

    <div
      v-if="wide"
      class="flex items-center gap-2 border-t border-border px-2 py-1.5"
    >
      <Button
        variant="outline"
        size="sm"
        class="min-h-[var(--control-h-lg,2.25rem)] shrink-0"
        :disabled="index === 0 || submitting"
        @click="emit('prev')"
      >
        Sebelumnya
      </Button>

      <button
        type="button"
        class="flex min-h-[var(--control-h-lg,2.25rem)] shrink-0 items-center gap-1.5 rounded-md border px-3 text-control font-medium transition-colors motion-reduce:transition-none"
        :class="
          isDoubtful
            ? 'border-warning bg-warning-soft text-warning'
            : 'border-input bg-card text-muted-foreground'
        "
        :disabled="controlsLocked"
        @click="emit('toggleDoubtful')"
      >
        <span
          class="size-2.5 rounded-sm"
          :class="isDoubtful ? 'bg-warning' : 'bg-input'"
        />
        Ragu-ragu
      </button>

      <Button
        class="ml-auto min-h-[var(--control-h-lg,2.25rem)] shrink-0 font-semibold"
        :class="
          isLast
            ? 'bg-success text-white hover:bg-success'
            : 'bg-primary text-primary-foreground'
        "
        :disabled="controlsLocked || (isLast && !canSubmit)"
        @click="emit('next')"
      >
        {{ nextLabel }}
      </Button>
    </div>
  </Card>
</template>
