<script setup lang="ts">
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
  <dl
    v-if="detail"
    class="flex flex-wrap items-baseline gap-x-5 gap-y-1 text-control"
  >
    <div class="flex items-baseline gap-1.5">
      <dt class="text-muted-foreground">Jenis</dt>
      <dd class="font-medium">{{ typeLabel(detail.type) }}</dd>
    </div>
    <div class="flex items-baseline gap-1.5">
      <dt class="text-muted-foreground">Versi</dt>
      <dd class="font-medium">{{ detail.currentVersion }}</dd>
    </div>
  </dl>

  <div
    v-if="note"
    class="rounded-md border border-destructive/40 bg-destructive/5 p-3 text-control"
    role="status"
  >
    Catatan penyetuju: {{ note }}
  </div>

  <template v-if="!canEdit">
    <div
      class="rounded-md border bg-muted/30 p-3 text-control"
      role="status"
    >
      Paket ini tidak bisa diubah. Anda hanya bisa melihat soalnya.
    </div>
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
