<script setup lang="ts">
import { ref, watch } from 'vue'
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
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import type { ExtracurricularScore } from '../types'

const props = defineProps<{
  target: ExtracurricularScore | null
}>()

const open = defineModel<boolean>('open', { required: true })
const emit = defineEmits<{
  save: [enrollmentId: string, description: string]
}>()

const draft = ref('')

watch(
  [open, () => props.target],
  ([isOpen, target]) => {
    if (isOpen && target) {
      draft.value = target.description ?? ''
    }
  },
  { immediate: true },
)

function handleSave() {
  if (!props.target) return
  emit('save', props.target.enrollmentId, draft.value.trim())
  open.value = false
}
</script>

<template>
  <Dialog v-model:open="open">
    <DialogContent
      size="md"
      @open-auto-focus.prevent
    >
      <DialogHeader standard>
        <DialogTitle>Deskripsi Ekstrakurikuler</DialogTitle>
        <DialogDescription v-if="target">
          {{ target.studentName ?? '-' }}
          <template v-if="target.classroomCode">
            · {{ target.classroomCode }}
          </template>
        </DialogDescription>
      </DialogHeader>

      <DialogBody>
        <FloatingLabelField
          label="Deskripsi"
          :floating="Boolean(draft)"
        >
          <Textarea
            v-model="draft"
            rows="4"
            maxlength="500"
            placeholder="Catatan capaian ekstrakurikuler (opsional)"
          />
        </FloatingLabelField>
      </DialogBody>

      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          type="button"
          variant="outline"
          @click="open = false"
        >
          Batal
        </Button>
        <Button
          type="button"
          @click="handleSave"
        >
          Simpan
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
