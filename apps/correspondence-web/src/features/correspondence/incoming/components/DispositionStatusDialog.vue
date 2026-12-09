<script setup lang="ts">
import { watch } from 'vue'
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
import { FloatingField, FormControl, useForm } from '@mts241alikhlash/ui/form'
import {
  type AcceptableValue,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import {
  DISPOSITION_STATUS_LABELS,
  dispositionStatusSchema,
} from '../schemas/incomingSchemas'
import type {
  DispositionStatus,
  IncomingLetterDisposition,
  UpdateDispositionPayload,
} from '../types'

const props = withDefaults(
  defineProps<{
    open: boolean
    disposition: IncomingLetterDisposition | null
    submitting?: boolean
    errorMessage?: string | null
  }>(),
  {
    submitting: false,
    errorMessage: null,
  },
)

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: { id: string; data: UpdateDispositionPayload }]
}>()

const { handleSubmit, resetForm, setFieldValue } = useForm({
  validationSchema: dispositionStatusSchema,
  initialValues: {
    status: 'PENDING' as DispositionStatus,
    completionNote: '',
  },
})

watch(
  () => [props.open, props.disposition] as const,
  ([isOpen, disposition]) => {
    if (!isOpen || !disposition) return
    resetForm({
      values: {
        status: disposition.status,
        completionNote: disposition.completionNote ?? '',
      },
    })
  },
  { immediate: true },
)

function handleStatusChange(value: AcceptableValue): void {
  if (value === 'PENDING' || value === 'IN_PROGRESS' || value === 'DONE') {
    setFieldValue('status', value)
  }
}

const onSubmit = handleSubmit((form) => {
  if (!props.disposition) return
  emit('submit', {
    id: props.disposition.id,
    data: {
      status: form.status,
      completionNote: form.completionNote.trim() || null,
    },
  })
})

const STATUS_OPTIONS = Object.entries(DISPOSITION_STATUS_LABELS) as [
  DispositionStatus,
  string,
][]
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent
      size="md"
      data-testid="disposition-status-dialog"
    >
      <DialogHeader standard>
        <DialogTitle>Ubah Status Disposisi</DialogTitle>
        <DialogDescription>
          Perbarui status tindak lanjut dan catatan penyelesaian disposisi atas
          nama penerima.
        </DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="onSubmit"
      >
        <DialogBody class="space-y-3">
          <Alert
            v-if="errorMessage"
            variant="destructive"
            role="alert"
          >
            <AlertDescription>{{ errorMessage }}</AlertDescription>
          </Alert>

          <dl
            v-if="disposition"
            class="flex flex-wrap items-start justify-between gap-x-6 gap-y-2 rounded-md border bg-muted/30 px-4 py-2"
          >
            <div class="flex flex-col gap-0.5">
              <dt class="text-control text-muted-foreground">Penerima</dt>
              <dd class="text-control font-medium text-foreground">
                {{ disposition.assigneeNameSnapshot }}
              </dd>
            </div>
            <div
              v-if="disposition.assigneePositionSnapshot"
              class="flex flex-col gap-0.5"
            >
              <dt class="text-control text-muted-foreground">Jabatan</dt>
              <dd class="text-control font-medium text-foreground">
                {{ disposition.assigneePositionSnapshot }}
              </dd>
            </div>
          </dl>

          <FloatingField
            v-slot="{ value }"
            name="status"
            label="Status Disposisi"
            always-float
            required
          >
            <Select
              :model-value="value"
              :disabled="submitting"
              @update:model-value="handleStatusChange"
            >
              <FormControl>
                <SelectTrigger class="w-full">
                  <SelectValue />
                </SelectTrigger>
              </FormControl>
              <SelectContent>
                <SelectItem
                  v-for="[key, label] in STATUS_OPTIONS"
                  :key="key"
                  :value="key"
                >
                  {{ label }}
                </SelectItem>
              </SelectContent>
            </Select>
          </FloatingField>

          <FloatingField
            v-slot="{ componentField }"
            name="completionNote"
            label="Catatan Tindak Lanjut (Opsional)"
            always-float
          >
            <FormControl>
              <Textarea
                v-bind="componentField"
                rows="3"
                :disabled="submitting"
              />
            </FormControl>
          </FloatingField>
        </DialogBody>

        <DialogFooter
          standard
          class="justify-between"
        >
          <Button
            type="button"
            variant="outline"
            :disabled="submitting"
            @click="emit('update:open', false)"
          >
            Batal
          </Button>
          <Button
            type="submit"
            :disabled="submitting"
          >
            {{ submitting ? 'Menyimpan...' : 'Simpan Status' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
