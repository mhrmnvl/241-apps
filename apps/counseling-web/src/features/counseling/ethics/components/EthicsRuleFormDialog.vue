<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { watch } from 'vue'
import { useForm } from '@mts241alikhlash/ui/form'
import {
  ethicsRuleFormSchema,
  toCreateEthicsRuleInput,
  toUpdateEthicsRuleInput,
} from '../schemas/ethicsSchema'
import type {
  CreateEthicsRuleInput,
  EthicsRule,
  EthicsSeverity,
  UpdateEthicsRuleInput,
} from '../types'
import EthicsRuleFormFields from './EthicsRuleFormFields.vue'

const props = defineProps<{
  open: boolean
  editing: EthicsRule | null
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  create: [payload: CreateEthicsRuleInput]
  update: [payload: { id: string; data: UpdateEthicsRuleInput }]
}>()

const { handleSubmit, resetForm, values, setFieldValue } = useForm({
  validationSchema: ethicsRuleFormSchema,
  initialValues: {
    code: '',
    article: '',
    title: '',
    description: '',
    severity: 'LIGHT' as EthicsSeverity,
    points: 0,
    defaultSanction: '',
    isActive: true,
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
        article: editing?.article ?? '',
        title: editing?.title ?? '',
        description: editing?.description ?? '',
        severity: editing?.severity ?? 'LIGHT',
        points: editing?.points ?? 0,
        defaultSanction: editing?.defaultSanction ?? '',
        isActive: editing?.isActive ?? true,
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
      data: toUpdateEthicsRuleInput(form),
    })
    return
  }
  emit('create', toCreateEthicsRuleInput(form))
})
</script>

<template>
  <FormDialog
    :open="open"
    :title="editing ? 'Ubah Aturan Kode Etik' : 'Tambah Aturan Kode Etik'"
    description="Kelola daftar aturan tata tertib santri, poin pelanggaran, dan sanksi bawaan."
    size="xl"
    submit-label="Simpan"
    submitting-label="Menyimpan..."
    :submitting="submitting"
    :error-message="errorMessage"
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
    <EthicsRuleFormFields
      :is-active="values.isActive"
      :disabled="submitting"
      @update:is-active="setFieldValue('isActive', $event)"
    />
  </FormDialog>
</template>
