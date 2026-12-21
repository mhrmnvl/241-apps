<script setup lang="ts">
import { AlertCircle, Info } from '@lucide/vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Input } from '@mts241alikhlash/ui/input'
import { Label } from '@mts241alikhlash/ui/label'
import QuestionEditor from '@/features/exam-bank/components/QuestionEditor.vue'
import QuestionPreview from '@/features/exam-bank/components/QuestionPreview.vue'
import {
  typeLabel,
  type QuestionDetail,
  type QuestionDraft,
  type QuestionType,
} from '@/features/exam-bank/types'

defineProps<{
  detail: QuestionDetail | null
  note: string | undefined
  canEdit: boolean
  type: QuestionType
  draft: QuestionDraft
}>()

const emit = defineEmits<{
  'update:draft': [value: QuestionDraft]
  updatePoints: [value: string | number]
}>()
</script>

<template>
  <Card
    v-if="detail"
    gap="none"
    class="shrink-0"
  >
    <CardHeader standard>
      <CardTitle size="md">Detail Soal</CardTitle>
    </CardHeader>
    <CardContent
      variant="standard"
      class="space-y-4"
    >
      <dl class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
        <div>
          <dt class="text-[var(--text-label)] text-muted-foreground">Jenis</dt>
          <dd class="mt-0.5 font-medium">{{ typeLabel(detail.type) }}</dd>
        </div>
        <div>
          <dt class="text-[var(--text-label)] text-muted-foreground">Versi</dt>
          <dd class="mt-0.5 font-medium tabular-nums">
            {{ detail.currentVersion }}
          </dd>
        </div>
        <div>
          <dt class="text-[var(--text-label)] text-muted-foreground">Poin</dt>
          <dd class="mt-0.5 font-medium tabular-nums">
            {{ detail.current.points }}
          </dd>
        </div>
      </dl>
      <Alert v-if="!canEdit">
        <Info class="size-4" />
        <AlertDescription>
          Paket ini tidak bisa diubah. Anda hanya bisa melihat soalnya.
        </AlertDescription>
      </Alert>
    </CardContent>
  </Card>

  <Alert
    v-if="note"
    variant="destructive"
  >
    <AlertCircle class="size-4" />
    <AlertDescription>Catatan penyetuju: {{ note }}</AlertDescription>
  </Alert>

  <template v-if="!canEdit">
    <QuestionPreview
      v-if="detail"
      :type="detail.type"
      :body-html="detail.current.bodyHtml"
      :content="detail.current.content"
      :points="detail.current.points"
    />
  </template>
  <template v-else>
    <QuestionEditor
      :model-value="draft"
      :type="type"
      @update:model-value="emit('update:draft', $event)"
    >
      <template #answer-actions>
        <Label
          for="edit-points"
          class="text-muted-foreground"
        >
          Poin
        </Label>
        <Input
          id="edit-points"
          :model-value="Number.isNaN(draft.points) ? '' : String(draft.points)"
          type="number"
          inputmode="decimal"
          min="0.25"
          max="100"
          step="0.25"
          class="h-[var(--control-h-sm,1.5rem)] w-14 appearance-none text-center [&::-webkit-inner-spin-button]:appearance-none [&::-webkit-outer-spin-button]:appearance-none"
          @update:model-value="emit('updatePoints', $event)"
        />
      </template>
    </QuestionEditor>
    <QuestionPreview
      :type="type"
      :body-html="draft.bodyHtml"
      :content="draft.content"
      :points="draft.points"
    />
  </template>
</template>
