<script setup lang="ts">
import { useId } from 'vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { displayTitle } from '../logic/exam'
import type { MyExam } from '../types'

defineProps<{
  exam: MyExam | null
  code: string
  loading: boolean
  submitting: boolean
  error: string | null
  resumeSessionId: string | null
  sebRequired: boolean
}>()

const emit = defineEmits<{
  'update:code': [value: string]
  start: []
  openSebGuide: []
}>()

const fieldId = useId()
</script>

<template>
  <Card
    gap="none"
    class="overflow-hidden"
  >
    <CardHeader standard>
      <CardTitle size="lg">
        {{ resumeSessionId ? 'Masukkan Token Kembali' : 'Token Ujian' }}
      </CardTitle>
    </CardHeader>

    <CardContent
      variant="standard"
      class="space-y-4"
    >
      <div
        v-if="loading"
        class="space-y-2"
      >
        <Skeleton class="h-3.5 w-20" />
        <Skeleton class="h-5 w-3/4" />
        <Skeleton class="h-3.5 w-24" />
      </div>
      <div
        v-else-if="exam"
        class="space-y-1"
      >
        <p class="font-medium">{{ displayTitle(exam) }}</p>
        <p class="text-control text-muted-foreground">
          {{ exam.durationMinutes }} menit
        </p>
      </div>
      <div
        v-else-if="error && !exam"
        class="rounded-md border border-destructive/40 bg-destructive/5 p-3 text-control text-destructive"
        role="alert"
      >
        {{ error }}
      </div>

      <p class="text-control text-muted-foreground">
        {{
          resumeSessionId
            ? 'Anda keluar dari aplikasi. Minta token terbaru kepada pengawas ruangan untuk melanjutkan.'
            : 'Minta token kepada pengawas ruangan, lalu masukkan di bawah ini.'
        }}
      </p>

      <FloatingLabelField
        v-if="!error || exam"
        label="Token ujian"
        :for="fieldId"
        floating
      >
        <Input
          :id="fieldId"
          :model-value="code"
          class="min-h-[var(--control-h-lg,2.25rem)]"
          :disabled="submitting || loading"
          autocomplete="off"
          autocapitalize="characters"
          placeholder="Enam huruf/angka"
          @update:model-value="emit('update:code', String($event ?? ''))"
          @keyup.enter="emit('start')"
        />
      </FloatingLabelField>

      <p
        v-if="error && exam"
        class="text-control text-destructive"
      >
        {{ error }}
      </p>

      <Button
        v-if="sebRequired"
        variant="outline"
        class="min-h-[var(--control-h-lg,2.25rem)] w-full"
        @click="emit('openSebGuide')"
      >
        Panduan Safe Exam Browser
      </Button>

      <Button
        v-if="!error || exam"
        class="min-h-[var(--control-h-lg,2.25rem)] w-full"
        :disabled="submitting || loading || !code.trim()"
        @click="emit('start')"
      >
        {{
          submitting
            ? 'Memulai…'
            : resumeSessionId
              ? 'Lanjutkan Ujian'
              : 'Mulai Ujian'
        }}
      </Button>

      <p class="text-center text-control text-muted-foreground">
        Layar dikunci selama ujian berlangsung.
      </p>
    </CardContent>
  </Card>
</template>
