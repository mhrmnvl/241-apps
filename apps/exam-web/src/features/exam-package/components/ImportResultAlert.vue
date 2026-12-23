<script setup lang="ts">
import { refusalSentence } from '@mts241alikhlash/web-shared/utils/error-sentences'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import type { ImportResult } from '@/features/exam-bank/types'

defineProps<{
  result: ImportResult
}>()

const emit = defineEmits<{
  back: []
}>()
</script>

<template>
  <Alert
    :variant="result.errors.length > 0 ? 'destructive' : 'default'"
    data-testid="import-result"
  >
    <AlertDescription>
      <p class="font-medium text-foreground">
        {{ result.created }} soal ditambahkan ke paket
        <template v-if="result.errors.length > 0">
          , {{ result.errors.length }} baris gagal
        </template>
      </p>
      <ul
        v-if="result.errors.length > 0"
        class="space-y-1"
      >
        <li
          v-for="error in result.errors"
          :key="`${error.row}-${refusalSentence(error.refusal)}`"
          data-testid="import-error"
        >
          Baris {{ error.row }}: {{ refusalSentence(error.refusal) }}
        </li>
      </ul>
      <Button
        v-if="result.created > 0"
        type="button"
        variant="outline"
        @click="emit('back')"
      >
        Kembali ke paket
      </Button>
    </AlertDescription>
  </Alert>
</template>
