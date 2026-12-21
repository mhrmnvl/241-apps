<script setup lang="ts">
import { computed, ref, useId, watch } from 'vue'
import { toast } from 'vue-sonner'
import * as z from 'zod'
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
import {
  FloatingField,
  FormControl,
  toTypedSchema,
  useForm,
} from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { examGradingApi } from '../api/examGradingApi'
import type { GradingItem } from '../types'

const props = defineProps<{ sessionId: string; items: GradingItem[] }>()
const open = defineModel<boolean>('open', { required: true })
const emit = defineEmits<{ done: [] }>()

const formId = useId()
const busy = ref(false)
const total = computed(() =>
  props.items.reduce((sum, item) => sum + item.points, 0),
)

const schema = toTypedSchema(
  z.object({
    reason: z
      .string()
      .trim()
      .min(1, 'Alasan koreksi wajib diisi')
      .max(500, 'Alasan maksimal 500 karakter'),
  }),
)

const { handleSubmit, resetForm } = useForm({
  validationSchema: schema,
  initialValues: { reason: '' },
})

watch(open, (value) => {
  if (value) resetForm({ values: { reason: '' } })
})

const confirm = handleSubmit(async (values) => {
  if (busy.value) return
  busy.value = true
  let failed = 0
  for (const item of props.items) {
    try {
      await examGradingApi.grade(props.sessionId, item.questionId, {
        score: item.points,
        note: values.reason,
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
})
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
        <form
          :id="formId"
          class="space-y-4"
          @submit.prevent="confirm"
        >
          <FloatingField
            v-slot="{ componentField }"
            name="reason"
            label="Alasan koreksi"
            required
          >
            <FormControl>
              <Input
                v-bind="componentField"
                maxlength="500"
              />
            </FormControl>
          </FloatingField>
        </form>
      </DialogBody>
      <DialogFooter standard>
        <Button
          variant="outline"
          type="button"
          :disabled="busy"
          @click="open = false"
        >
          Batal
        </Button>
        <Button
          type="submit"
          :form="formId"
          :disabled="busy"
        >
          {{ busy ? 'Menyimpan…' : 'Beri Poin' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
