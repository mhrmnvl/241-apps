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
  AccountItem,
  CreateAccountPayload,
  UpdateAccountPayload,
} from '../../shared/types'
import { accountFormSchema } from '../schemas/accountSchema'
import AccountFormFields from './AccountFormFields.vue'

const props = defineProps<{
  open: boolean
  accounts: AccountItem[]
  editing: AccountItem | null
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  create: [payload: CreateAccountPayload]
  update: [payload: { id: string; data: UpdateAccountPayload }]
}>()

const isSystem = computed(() => props.editing?.isSystem ?? false)

const { handleSubmit, resetForm, values, setFieldValue } = useForm({
  validationSchema: accountFormSchema,
  initialValues: {
    code: '',
    name: '',
    type: 'ASSET' as AccountItem['type'],
    normalBalance: 'DEBIT' as AccountItem['normalBalance'],
    restriction: 'NONE' as 'NONE' | 'UNRESTRICTED' | 'RESTRICTED',
    parentId: '',
    isPosting: true,
  },
})

const headerParentOptions = computed(() =>
  props.accounts
    .filter(
      (item) =>
        !item.isPosting &&
        item.type === values.type &&
        item.id !== props.editing?.id,
    )
    .map((item) => ({
      value: item.id,
      label: `${item.code} - ${item.name}`,
    })),
)

watch(
  () => values.type,
  (nextType) => {
    if (!props.editing) {
      setFieldValue(
        'normalBalance',
        nextType === 'ASSET' || nextType === 'EXPENSE' ? 'DEBIT' : 'CREDIT',
      )
    }
    if (
      values.parentId &&
      !headerParentOptions.value.some((opt) => opt.value === values.parentId)
    ) {
      setFieldValue('parentId', '')
    }
  },
)

watch(
  () => [props.open, props.editing] as const,
  ([isOpen, editing]) => {
    if (!isOpen) return
    resetForm({
      values: {
        code: editing?.code ?? '',
        name: editing?.name ?? '',
        type: editing?.type ?? 'ASSET',
        normalBalance: editing?.normalBalance ?? 'DEBIT',
        restriction: editing?.restriction ?? 'NONE',
        parentId: editing?.parentId ?? '',
        isPosting: editing?.isPosting ?? true,
      },
    })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((form) => {
  const restriction = form.restriction === 'NONE' ? null : form.restriction
  const parentId = form.parentId || null

  if (props.editing) {
    emit('update', {
      id: props.editing.id,
      data: isSystem.value
        ? { name: form.name.trim() }
        : {
            code: form.code.trim(),
            name: form.name.trim(),
            type: form.type,
            normalBalance: form.normalBalance,
            restriction,
            parentId,
            isPosting: form.isPosting,
          },
    })
    return
  }

  emit('create', {
    code: form.code.trim(),
    name: form.name.trim(),
    type: form.type,
    normalBalance: form.normalBalance,
    restriction,
    parentId,
    isPosting: form.isPosting,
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
      size="xl"
      data-testid="account-form-dialog"
      @open-auto-focus.prevent
    >
      <DialogHeader standard>
        <DialogTitle>
          {{ editing ? 'Ubah Akun COA' : 'Tambah Akun COA' }}
        </DialogTitle>
        <DialogDescription>
          Kelola kode akun, tipe laporan keuangan, saldo normal, dan induk
          hierarki COA.
        </DialogDescription>
      </DialogHeader>

      <form
        id="account-form"
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="onSubmit"
      >
        <DialogBody class="grid gap-4 sm:grid-cols-2">
          <Alert
            v-if="errorMessage"
            variant="destructive"
            role="alert"
            class="sm:col-span-2"
          >
            <AlertDescription>{{ errorMessage }}</AlertDescription>
          </Alert>

          <AccountFormFields
            :is-system="isSystem"
            :submitting="submitting"
            :header-parent-options="headerParentOptions"
            :is-posting="Boolean(values.isPosting)"
            @update:is-posting="(val) => setFieldValue('isPosting', val)"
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
