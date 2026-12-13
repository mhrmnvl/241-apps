<script setup lang="ts">
import { computed, ref, useId, watch } from 'vue'
import { toast } from 'vue-sonner'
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
import { Input } from '@mts241alikhlash/ui/input'
import { examGradingApi } from '../api/examGradingApi'
import type { GradingItem } from '../types'

const props = defineProps<{ sessionId: string; items: GradingItem[] }>()
const open = defineModel<boolean>('open', { required: true })
const emit = defineEmits<{ done: [] }>()

const reason = ref('')
const busy = ref(false)
const fieldId = useId()
const total = computed(() =>
  props.items.reduce((sum, item) => sum + item.points, 0),
)

watch(open, (value) => {
  if (value) reason.value = ''
})

async function confirm() {
  const note = reason.value.trim()
  if (note === '' || busy.value) return
  busy.value = true
  let failed = 0
  for (const item of props.items) {
    try {
      await examGradingApi.grade(props.sessionId, item.questionId, {
        score: item.points,
        note,
      })
    } catch {
      failed += 1
    }
  }
  busy.value = false
  if (failed > 0) toast.error(`${failed} soal gagal diberi poin.`)
  else toast.success('Poin soal kosong diberikan.')
  open.value = false
  emit('done')
}
</script>

<template>
  <Dialog v-model:open="open">
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Beri Poin Soal Kosong</DialogTitle>
        <DialogDescription>
          {{ items.length }} soal objektif yang tidak dijawab diberi poin penuh
          ({{ total }} poin). Gunakan hanya untuk siswa yang terkendala saat
          ujian.
        </DialogDescription>
      </DialogHeader>
      <DialogBody>
        <FloatingLabelField
          label="Alasan koreksi"
          :for="fieldId"
          floating
          required
        >
          <Input
            :id="fieldId"
            v-model="reason"
            maxlength="500"
          />
        </FloatingLabelField>
      </DialogBody>
      <DialogFooter standard>
        <Button
          variant="outline"
          type="button"
          @click="open = false"
        >
          Batal
        </Button>
        <Button
          type="button"
          :disabled="reason.trim() === '' || busy"
          @click="confirm"
        >
          {{ busy ? 'Menyimpan…' : 'Beri Poin' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
