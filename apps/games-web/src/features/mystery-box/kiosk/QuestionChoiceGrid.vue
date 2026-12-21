<script setup lang="ts">
import { Check, X } from '@lucide/vue'
import type {
  ChoiceKey,
  MultipleChoiceOption,
} from '@/features/question-bank/domain/types'

const props = defineProps<{
  options: MultipleChoiceOption[]
  correctKey: ChoiceKey
  selectedChoice: ChoiceKey | null
  resolved: boolean
}>()

const emit = defineEmits<{
  select: [key: ChoiceKey]
}>()

const OPTION_BADGE: Record<ChoiceKey, string> = {
  A: 'bg-sky-500 text-white',
  B: 'bg-amber-500 text-slate-950',
  C: 'bg-violet-500 text-white',
  D: 'bg-teal-500 text-white',
}

function choiceButtonClass(key: ChoiceKey): string {
  if (!props.resolved) {
    return 'arcade-btn border-white/15 bg-slate-800/95 hover:border-indigo-400 hover:bg-slate-700 text-white'
  }
  if (key === props.correctKey) {
    return 'score-pop border-emerald-300 bg-gradient-to-r from-emerald-600 to-teal-600 text-white shadow-lg shadow-emerald-950/60'
  }
  if (key === props.selectedChoice) {
    return 'choice-wrong-shake border-rose-300 bg-gradient-to-r from-rose-600 to-pink-600 text-white'
  }
  return 'border-slate-800 bg-slate-900/60 text-slate-500 opacity-60'
}
</script>

<template>
  <div class="grid gap-4 sm:grid-cols-2">
    <button
      v-for="opt in options"
      :key="opt.key"
      type="button"
      :data-testid="`choice-${opt.key}`"
      :disabled="resolved"
      class="flex items-center gap-4 rounded-2xl border-2 p-4 text-left text-xl font-bold transition disabled:cursor-default sm:text-2xl"
      :class="choiceButtonClass(opt.key)"
      @click="emit('select', opt.key)"
    >
      <span
        class="font-game flex size-12 shrink-0 items-center justify-center rounded-xl text-2xl font-bold shadow"
        :class="
          resolved && opt.key === correctKey
            ? 'bg-white text-emerald-700'
            : resolved && opt.key === selectedChoice
              ? 'bg-white text-rose-700'
              : OPTION_BADGE[opt.key]
        "
      >
        <Check
          v-if="resolved && opt.key === correctKey"
          class="size-7"
        />
        <X
          v-else-if="resolved && opt.key === selectedChoice"
          class="size-7"
        />
        <template v-else>{{ opt.key }}</template>
      </span>
      <span class="leading-snug">{{ opt.text }}</span>
    </button>
  </div>
</template>
