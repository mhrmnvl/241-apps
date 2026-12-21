<script setup lang="ts">
import { reactive, ref, watch } from 'vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { Input } from '@mts241alikhlash/ui/input'
import { Label } from '@mts241alikhlash/ui/label'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import type { QuestionItem } from '../domain/types'
import {
  buildQuestionFromDraft,
  createQuestionDraft,
} from '../schemas/pack-form-schemas'
import ChoiceOptionsEditor from './ChoiceOptionsEditor.vue'
import QuestionImageField from './QuestionImageField.vue'

const props = defineProps<{
  open: boolean
  editing: QuestionItem | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  save: [item: QuestionItem]
}>()

const draft = reactive(createQuestionDraft(null))
const errorMessage = ref<string | null>(null)
const processingImage = ref(false)
const imageResetKey = ref(0)

watch(
  () => [props.open, props.editing] as const,
  ([isOpen, editing]) => {
    imageResetKey.value += 1
    if (!isOpen) return
    Object.assign(draft, createQuestionDraft(editing))
    errorMessage.value = null
  },
  { immediate: true },
)

function onSubmit(): void {
  const result = buildQuestionFromDraft(draft, props.editing?.id)
  if (!result.ok) {
    errorMessage.value = result.error
    return
  }
  emit('save', result.item)
  emit('update:open', false)
}
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="xl">
      <DialogHeader standard>
        <DialogTitle>
          {{ editing ? 'Ubah Soal' : 'Tambah Soal Baru' }}
        </DialogTitle>
        <DialogDescription>
          Pilih tipe Pilihan Ganda atau Tanya-Jawab Singkat. Gambar bersifat
          opsional.
        </DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="onSubmit"
      >
        <DialogBody class="space-y-4">
          <Alert
            v-if="errorMessage"
            variant="destructive"
            role="alert"
          >
            <AlertDescription>{{ errorMessage }}</AlertDescription>
          </Alert>

          <div class="flex flex-wrap gap-2">
            <Button
              type="button"
              size="sm"
              :variant="
                draft.type === 'MULTIPLE_CHOICE' ? 'default' : 'outline'
              "
              @click="draft.type = 'MULTIPLE_CHOICE'"
            >
              Pilihan Ganda (A–D)
            </Button>
            <Button
              type="button"
              size="sm"
              :variant="draft.type === 'SHORT_ANSWER' ? 'default' : 'outline'"
              @click="draft.type = 'SHORT_ANSWER'"
            >
              Tanya-Jawab Singkat
            </Button>
          </div>

          <div class="space-y-1.5">
            <Label for="q-prompt">Pertanyaan *</Label>
            <Textarea
              id="q-prompt"
              v-model="draft.prompt"
              rows="3"
              placeholder="Tulis pertanyaan di sini..."
            />
          </div>

          <div
            v-if="draft.type === 'SHORT_ANSWER'"
            class="space-y-1.5"
          >
            <Label for="q-answer">Kunci Jawaban *</Label>
            <Input
              id="q-answer"
              v-model="draft.answer"
              placeholder="Jawaban yang benar..."
            />
          </div>

          <ChoiceOptionsEditor
            v-else
            v-model:option-a="draft.optionA"
            v-model:option-b="draft.optionB"
            v-model:option-c="draft.optionC"
            v-model:option-d="draft.optionD"
            v-model:correct-key="draft.correctKey"
          />

          <div class="space-y-1.5">
            <Label for="q-points">Poin Khusus (opsional)</Label>
            <Input
              id="q-points"
              v-model="draft.pointsText"
              inputmode="numeric"
              placeholder="Kosongkan untuk ikut poin sesi"
            />
          </div>

          <QuestionImageField
            v-model="draft.imageDataUrl"
            :reset-key="imageResetKey"
            @update:processing="processingImage = $event"
            @error="errorMessage = $event"
          />
        </DialogBody>

        <DialogFooter>
          <Button
            type="button"
            variant="outline"
            @click="emit('update:open', false)"
          >
            Batal
          </Button>
          <Button
            type="submit"
            :disabled="processingImage"
          >
            Simpan Soal
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
