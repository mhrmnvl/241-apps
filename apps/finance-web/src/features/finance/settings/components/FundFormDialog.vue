<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { computed, watch } from 'vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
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
  <FormDialog
    :open="open"
    :title="editing ? 'Ubah Pos Dana' : 'Tambah Pos Dana'"
    description="Kelola identitas, sifat pembatasan, dan urutan tampilan pos dana."
    data-testid="fund-form-dialog"
    submit-label="Simpan"
    submitting-label="Menyimpan..."
    :submitting="submitting"
    :error-message="errorMessage"
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
    <Alert v-if="isSystem">
      <AlertDescription>
        Pos sistem seperti TABUNGAN hanya dapat diubah nama, deskripsi, dan
        urutannya.
      </AlertDescription>
    </Alert>

    <FundFormFields
      :is-system="isSystem"
      :submitting="submitting"
    />
  </FormDialog>
</template>
