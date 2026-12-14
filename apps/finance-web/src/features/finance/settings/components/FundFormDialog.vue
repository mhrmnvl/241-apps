<script setup lang="ts">
import { computed, watch } from 'vue'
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
import { useForm } from '@mts241alikhlash/ui/form'
import type {
  CreateFundPayload,
  FundItem,
  UpdateFundPayload,
} from '../../shared/types'
import { fundFormSchema } from '../schemas/fundSchema'
import FundFormFields from './FundFormFields.vue'

const props = defineProps<{
  open: boolean
  editing: FundItem | null
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  create: [payload: CreateFundPayload]
  update: [payload: { id: string; data: UpdateFundPayload }]
}>()

const isSystem = computed(() => props.editing?.isSystem ?? false)

const { handleSubmit, resetForm } = useForm({
  validationSchema: fundFormSchema,
  initialValues: {
    code: '',
    name: '',
    restriction: 'UNRESTRICTED' as FundItem['restriction'],
    description: '',
    sortOrder: 0,
  },
})

watch(
  () => [props.open, props.editing] as const,
  ([isOpen, editing]) => {
    if (!isOpen) return
    resetForm({
      values: {
        code: editing?.code ?? '',
        name: editing?.name ?? '',
        restriction: editing?.restriction ?? 'UNRESTRICTED',
        description: editing?.description ?? '',
        sortOrder: editing?.sortOrder ?? 0,
      },
    })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((form) => {
  if (props.editing) {
    emit('update', {
      id: props.editing.id,
      data: {
        ...(isSystem.value
          ? {}
          : {
              code: form.code.trim(),
              restriction: form.restriction,
            }),
        name: form.name.trim(),
        description: form.description.trim() || null,
        sortOrder: form.sortOrder,
      },
    })
    return
  }

  emit('create', {
    code: form.code.trim(),
    name: form.name.trim(),
    restriction: form.restriction,
    kind: 'OPERATIONAL',
    description: form.description.trim() || null,
    sortOrder: form.sortOrder,
    isActive: true,
  })
})
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent
      size="md"
      data-testid="fund-form-dialog"
    >
      <DialogHeader standard>
        <DialogTitle>
          {{ editing ? 'Ubah Pos Dana' : 'Tambah Pos Dana' }}
        </DialogTitle>
        <DialogDescription>
          Kelola identitas, sifat pembatasan, dan urutan tampilan pos dana.
        </DialogDescription>
      </DialogHeader>

      <form
        id="fund-form"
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

          <Alert v-if="isSystem">
            <AlertDescription>
              Pos sistem seperti TABUNGAN hanya dapat diubah nama, deskripsi,
              dan urutannya.
            </AlertDescription>
          </Alert>

          <FundFormFields
            :is-system="isSystem"
            :submitting="submitting"
          />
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
            {{ submitting ? 'Menyimpan...' : 'Simpan' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
