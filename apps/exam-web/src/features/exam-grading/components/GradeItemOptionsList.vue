<script setup lang="ts">
import { Check, X } from '@lucide/vue'
import QuestionHtml from '@/features/exam-bank/components/QuestionHtml.vue'
import type { GradingItem } from '../types'

export interface GradeOptionView {
  key: string
  label: string
  html: string | null
  text: string
  correct: boolean
  chosen: boolean
}

defineProps<{
  item: GradingItem
  options: GradeOptionView[]
  answer: string
  hasAnswer: boolean
  gradable: boolean
}>()
</script>

<template>
  <QuestionHtml
    class="[&>p:first-child]:!mt-0 [&>p:last-child]:!mb-0"
    :html="item.bodyHtml"
  />

  <ul
    v-if="options.length > 0"
    class="space-y-0.5 rounded-md border p-1 text-control"
  >
    <li
      v-for="option in options"
      :key="option.key"
      :class="[
        'flex items-start gap-2 rounded px-2 py-1',
        option.correct && 'bg-success-soft text-success',
        option.chosen &&
          !option.correct &&
          'bg-destructive-soft text-destructive',
      ]"
    >
      <span
        v-if="option.label"
        class="w-4 shrink-0"
      >
        {{ option.label }}
      </span>
      <QuestionHtml
        v-if="option.html !== null"
        class="min-w-0 flex-1 [&_p]:!my-0"
        :html="option.html"
      />
      <span
        v-else
        class="min-w-0 flex-1"
      >
        {{ option.text }}
      </span>
      <Check
        v-if="option.correct"
        class="mt-0.5 size-3.5 shrink-0"
        aria-label="Jawaban benar"
      />
      <X
        v-else-if="option.chosen"
        class="mt-0.5 size-3.5 shrink-0"
        aria-label="Jawaban siswa salah"
      />
    </li>
  </ul>

  <p
    v-if="options.length > 0 && !hasAnswer"
    class="text-muted-foreground"
  >
    {{
      gradable
        ? 'Tidak dijawab. Isi poin dan alasan jika siswa terkendala saat ujian.'
        : 'Tidak dijawab.'
    }}
  </p>

  <dl
    v-if="
      options.length === 0 ||
      item.guideHtml ||
      (item.acceptedAnswers && item.acceptedAnswers.length > 0)
    "
    class="grid grid-cols-[max-content_auto_minmax(0,1fr)] items-baseline gap-x-2 gap-y-1 rounded-md border px-3 py-2 text-control"
  >
    <template v-if="item.guideHtml">
      <dt class="text-muted-foreground">Pedoman</dt>
      <span
        class="text-muted-foreground"
        aria-hidden="true"
        >:</span
      >
      <dd>
        <QuestionHtml
          class="[&_p]:!my-0"
          :html="item.guideHtml"
        />
      </dd>
    </template>
    <template v-if="item.acceptedAnswers && item.acceptedAnswers.length > 0">
      <dt class="text-muted-foreground">Kunci jawaban</dt>
      <span
        class="text-muted-foreground"
        aria-hidden="true"
        >:</span
      >
      <dd>{{ item.acceptedAnswers.join(', ') }}</dd>
    </template>
    <template v-if="options.length === 0">
      <dt class="text-muted-foreground">Jawaban siswa</dt>
      <span
        class="text-muted-foreground"
        aria-hidden="true"
        >:</span
      >
      <dd
        :class="['whitespace-pre-wrap', !hasAnswer && 'text-muted-foreground']"
        dir="auto"
      >
        {{
          hasAnswer
            ? answer
            : gradable
              ? 'Tidak dijawab di aplikasi. Isi poin jika siswa menjawab di kertas.'
              : 'Tidak dijawab.'
        }}
      </dd>
    </template>
  </dl>
</template>
