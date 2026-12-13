<script setup lang="ts">
import { computed } from 'vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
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
  return null
})

function onInput(value: string | number) {
  const parsed = Number(String(value).replace(/\D/g, ''))
  emit('update', Number.isNaN(parsed) ? 0 : parsed)
}
</script>

<template>
  <div class="max-w-3xl space-y-6">
    <div class="space-y-1">
      <h3 class="text-base font-semibold text-foreground">Nilai</h3>
    </div>

    <div class="space-y-3">
      <label
        for="default-passing-score"
        class="block text-xs font-semibold tracking-wider text-muted-foreground uppercase"
      >
        Nilai Ketuntasan Minimum (KKM)
      </label>
      <Input
        id="default-passing-score"
        type="text"
        inputmode="numeric"
        class="w-28"
        :model-value="String(score)"
        :disabled="isSaving || !canEdit"
        :aria-invalid="Boolean(error)"
        @update:model-value="onInput"
      />
      <p class="max-w-prose text-sm text-muted-foreground">
        Dipakai hanya ketika sebuah mata pelajaran dinilai tetapi tidak
        tercantum di kurikulum tingkat dan tahun tersebut, jadi tidak ada KKM
        yang bisa dibaca. Nilai pada penugasan mengajar dan kurikulum selalu
        didahulukan.
      </p>
    </div>

    <Alert
      v-if="error"
      variant="destructive"
      role="alert"
    >
      <AlertDescription>{{ error }}</AlertDescription>
    </Alert>
  </div>
</template>
