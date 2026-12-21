<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { CardFooter } from '@mts241alikhlash/ui/card'
import SubmitConfirmButton from './SubmitConfirmButton.vue'

defineProps<{
  currentStep: number
  lastStep: number
  saving: boolean
  submitting: boolean
  editable: boolean
  waveClosed: boolean
  canSubmit: boolean
}>()

const emit = defineEmits<{
  previous: []
  next: []
  submit: []
}>()
</script>

<template>
  <CardFooter :class="currentStep === 0 ? 'justify-end' : 'justify-between'">
    <Button
      v-if="currentStep > 0"
      variant="outline"
      size="sm"
      :disabled="saving || submitting"
      @click="emit('previous')"
    >
      Sebelumnya
    </Button>
    <Button
      v-if="currentStep < lastStep"
      size="sm"
      :disabled="saving || submitting"
      @click="emit('next')"
    >
      {{ saving ? 'Menyimpan…' : 'Selanjutnya' }}
    </Button>
    <span
      v-else-if="editable && waveClosed"
      class="text-control text-destructive"
    >
      Gelombang ini sudah ditutup; formulir tidak dapat dikirim.
    </span>
    <SubmitConfirmButton
      v-else-if="editable"
      size="sm"
      :disabled="!canSubmit"
      :submitting="submitting"
      @confirm="emit('submit')"
    />
  </CardFooter>
</template>
