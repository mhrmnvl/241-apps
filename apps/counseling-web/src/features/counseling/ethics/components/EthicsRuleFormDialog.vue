<script setup lang="ts">
import { watch } from 'vue'
import { useForm } from '@mts241alikhlash/ui/form'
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
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="xl">
      <DialogHeader standard>
        <DialogTitle>
          {{ editing ? 'Ubah Aturan Kode Etik' : 'Tambah Aturan Kode Etik' }}
        </DialogTitle>
        <DialogDescription>
          Kelola daftar aturan tata tertib santri, poin pelanggaran, dan sanksi
          bawaan.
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

          <EthicsRuleFormFields
            :is-active="values.isActive"
            :disabled="submitting"
            @update:is-active="setFieldValue('isActive', $event)"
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
