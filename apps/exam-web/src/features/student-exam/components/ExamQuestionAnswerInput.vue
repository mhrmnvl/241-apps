<script setup lang="ts">
import { computed } from 'vue'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import type { AnswerPayload, Choice, PaperQuestion } from '../types'
import SessionQuestionHtml from './SessionQuestionHtml.vue'

const props = defineProps<{
  question: PaperQuestion
  answer?: AnswerPayload
  sessionId: string
  controlsLocked: boolean
}>()

const emit = defineEmits<{
  choose: [payload: AnswerPayload]
  toggleMulti: [key: Choice['key']]
}>()

const selectedKey = computed(() =>
  props.answer && 'key' in props.answer ? props.answer.key : null,
)
const selectedKeys = computed<Choice['key'][]>(() =>
  props.answer && 'keys' in props.answer ? props.answer.keys : [],
)
const selectedBool = computed(() =>
  props.answer && 'value' in props.answer ? props.answer.value : null,
)
const answerText = computed(() =>
  props.answer && 'text' in props.answer ? props.answer.text : '',
)

const letterOf = (position: number) => String.fromCharCode(65 + position)

const TF_OPTIONS = [
  { key: 'B', label: 'Benar', value: true },
  { key: 'S', label: 'Salah', value: false },
] as const
</script>

<template>
  <template v-if="question.type === 'MULTIPLE_CHOICE'">
    <button
      v-for="(choice, position) in question.choices ?? []"
      :key="choice.key"
      type="button"
      class="flex min-h-11 w-full cursor-pointer items-stretch overflow-hidden rounded-[var(--radius-md)] border text-left disabled:cursor-not-allowed disabled:opacity-60 md:min-h-[var(--control-h-lg,2.25rem)]"
      :class="
        selectedKey === choice.key
          ? 'border-primary bg-primary/[0.06]'
          : 'border-input bg-card'
      "
      :disabled="controlsLocked"
      @click="emit('choose', { key: choice.key })"
    >
      <span
        class="flex w-[var(--control-h-md)] shrink-0 items-center justify-center self-stretch border-r text-control font-semibold"
        :class="
          selectedKey === choice.key
            ? 'border-primary bg-primary text-primary-foreground'
            : 'border-input bg-foreground/[0.04] text-muted-foreground'
        "
      >
        {{ letterOf(position) }}
      </span>
      <SessionQuestionHtml
        class="min-w-0 flex-1 px-2.5 py-1.5 [&_p]:!my-0"
        :html="choice.html"
        :session-id="sessionId"
      />
    </button>
  </template>

  <template v-else-if="question.type === 'MULTIPLE_RESPONSE'">
    <p class="text-control text-muted-foreground">
      Pilih semua jawaban yang benar
    </p>
    <button
      v-for="(choice, position) in question.choices ?? []"
      :key="choice.key"
      type="button"
      class="flex min-h-11 w-full cursor-pointer items-stretch overflow-hidden rounded-[var(--radius-md)] border text-left disabled:cursor-not-allowed disabled:opacity-60 md:min-h-[var(--control-h-lg,2.25rem)]"
      :class="
        selectedKeys.includes(choice.key)
          ? 'border-primary bg-primary/[0.06]'
          : 'border-input bg-card'
      "
      :disabled="controlsLocked"
      @click="emit('toggleMulti', choice.key)"
    >
      <span
        class="flex w-[var(--control-h-md)] shrink-0 items-center justify-center self-stretch border-r text-control font-semibold"
        :class="
          selectedKeys.includes(choice.key)
            ? 'border-primary bg-primary text-primary-foreground'
            : 'border-input bg-foreground/[0.04] text-muted-foreground'
        "
      >
        {{ letterOf(position) }}
      </span>
      <SessionQuestionHtml
        class="min-w-0 flex-1 px-2.5 py-1.5 [&_p]:!my-0"
        :html="choice.html"
        :session-id="sessionId"
      />
    </button>
  </template>

  <template v-else-if="question.type === 'TRUE_FALSE'">
    <button
      v-for="option in TF_OPTIONS"
      :key="option.key"
      type="button"
      class="flex min-h-11 w-full cursor-pointer items-stretch overflow-hidden rounded-[var(--radius-md)] border text-left md:min-h-[var(--control-h-lg,2.25rem)]"
      :class="
        selectedBool === option.value
          ? 'border-primary bg-primary/[0.06]'
          : 'border-input bg-card'
      "
      :disabled="controlsLocked"
      @click="emit('choose', { value: option.value })"
    >
      <span
        class="flex w-[var(--control-h-md)] shrink-0 items-center justify-center self-stretch border-r text-control font-semibold"
        :class="
          selectedBool === option.value
            ? 'border-primary bg-primary text-primary-foreground'
            : 'border-input bg-foreground/[0.04] text-muted-foreground'
        "
      >
        {{ option.key }}
      </span>
      <span class="min-w-0 flex-1 px-2.5 py-1.5 text-control">
        {{ option.label }}
      </span>
    </button>
  </template>

  <Textarea
    v-else
    :model-value="answerText"
    :disabled="controlsLocked"
    :rows="question.type === 'ESSAY' ? 7 : 2"
    maxlength="20000"
    :placeholder="
      question.type === 'ESSAY' ? 'Jawaban Anda' : 'Jawaban singkat'
    "
    @update:model-value="(value) => emit('choose', { text: String(value) })"
  />
</template>
