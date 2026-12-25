<script setup lang="ts">
import { computed } from 'vue'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  PASSING_SCORE_MAX,
  PASSING_SCORE_MIN,
} from '../constants/passing-score'

const props = defineProps<{
  score: number
  isSaving: boolean
  canEdit?: boolean
}>()

const emit = defineEmits<{ update: [score: number] }>()

const error = computed(() => {
  if (!Number.isInteger(props.score))
    return 'Nilai harus berupa bilangan bulat.'
  if (props.score < PASSING_SCORE_MIN)
    return `Nilai minimal ${PASSING_SCORE_MIN}.`
  if (props.score > PASSING_SCORE_MAX)
    return `Nilai maksimal ${PASSING_SCORE_MAX}.`
  return undefined
})

function onInput(value: string | number) {
  const parsed = Number(String(value).replace(/\D/g, ''))
  emit('update', Number.isNaN(parsed) ? 0 : parsed)
}
</script>

<template>
  <div class="max-w-3xl space-y-2">
    <FloatingLabelField
      label="Nilai Ketuntasan Minimum (KKM)"
      for="default-passing-score"
      class="max-w-xs"
      :error="error"
      floating
    >
      <Input
        id="default-passing-score"
        type="text"
        inputmode="numeric"
        :model-value="String(score)"
        :disabled="isSaving || !canEdit"
        :aria-invalid="Boolean(error)"
        @update:model-value="onInput"
      />
    </FloatingLabelField>
    <p class="max-w-prose text-muted-foreground">
      Dipakai hanya ketika sebuah mata pelajaran dinilai tetapi tidak tercantum
      di kurikulum tingkat dan tahun tersebut, jadi tidak ada KKM yang bisa
      dibaca. Nilai pada penugasan mengajar dan kurikulum selalu didahulukan.
    </p>
  </div>
</template>
