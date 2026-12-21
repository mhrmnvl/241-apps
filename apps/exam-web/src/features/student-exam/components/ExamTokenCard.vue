<script setup lang="ts">
import { AlertCircle } from '@lucide/vue'
import * as z from 'zod'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  FloatingField,
  FormControl,
  toTypedSchema,
  useForm,
} from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { displayTitle } from '../logic/exam'
import type { MyExam } from '../types'

const props = defineProps<{
  exam: MyExam | null
  loading: boolean
  submitting: boolean
  error: string | null
  resumeSessionId: string | null
  sebRequired: boolean
}>()

const emit = defineEmits<{
  start: [code: string]
  openSebGuide: []
}>()

const schema = toTypedSchema(
  z.object({
    code: z.string().trim().min(1, 'Token ujian wajib diisi'),
  }),
)

const { handleSubmit } = useForm({
  validationSchema: schema,
  initialValues: { code: '' },
})

const submit = handleSubmit((values) => {
  if (props.submitting || props.loading) return
  emit('start', values.code)
})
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
      <Alert
        v-else-if="error && !exam"
        variant="destructive"
      >
        <AlertCircle class="size-4" />
        <AlertDescription>{{ error }}</AlertDescription>
      </Alert>

      <p class="text-control text-muted-foreground">
        {{
          resumeSessionId
            ? 'Anda keluar dari aplikasi. Minta token terbaru kepada pengawas ruangan untuk melanjutkan.'
            : 'Minta token kepada pengawas ruangan, lalu masukkan di bawah ini.'
        }}
      </p>

      <form
        v-if="!error || exam"
        class="space-y-4"
        @submit.prevent="submit"
      >
        <Alert
          v-if="error && exam"
          variant="destructive"
        >
          <AlertCircle class="size-4" />
          <AlertDescription>{{ error }}</AlertDescription>
        </Alert>

        <FloatingField
          v-slot="{ componentField }"
          name="code"
          label="Token ujian"
          required
        >
          <FormControl>
            <Input
              v-bind="componentField"
              class="min-h-[var(--control-h-lg,2.25rem)]"
              :disabled="submitting || loading"
              autocomplete="off"
              autocapitalize="characters"
            />
          </FormControl>
        </FloatingField>

        <Button
          v-if="sebRequired"
          type="button"
          variant="outline"
          class="min-h-[var(--control-h-lg,2.25rem)] w-full"
          @click="emit('openSebGuide')"
        >
          Panduan Safe Exam Browser
        </Button>

        <Button
          type="submit"
          class="min-h-[var(--control-h-lg,2.25rem)] w-full"
          :disabled="submitting || loading"
        >
          {{
            submitting
              ? 'Memulai…'
              : resumeSessionId
                ? 'Lanjutkan Ujian'
                : 'Mulai Ujian'
          }}
        </Button>
      </form>

      <p class="text-center text-control text-muted-foreground">
        Layar dikunci selama ujian berlangsung.
      </p>
    </CardContent>
  </Card>
</template>
