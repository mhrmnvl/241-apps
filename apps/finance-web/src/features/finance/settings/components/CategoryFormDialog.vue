<script setup lang="ts">
import { computed, nextTick, watch } from 'vue'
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
  CreateCategoryPayload,
  TransactionCategoryItem,
  UpdateCategoryPayload,
} from '../../shared/types'
import { createCategoryFormSchema } from '../schemas/fundSchema'
import CategoryFormFields from './CategoryFormFields.vue'

const props = defineProps<{
  open: boolean
  fundId: string
  accounts: AccountItem[]
  editing: TransactionCategoryItem | null
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  create: [payload: { fundId: string; data: CreateCategoryPayload }]
  update: [
    payload: {
      fundId: string
      categoryId: string
      data: UpdateCategoryPayload
    },
  ]
}>()

const schema = createCategoryFormSchema(() => props.accounts)

const { handleSubmit, resetForm, values, setFieldValue } = useForm({
  validationSchema: schema,
  initialValues: {
    code: '',
    name: '',
    direction: 'INFLOW' as TransactionCategoryItem['direction'],
    scope: 'GENERAL' as TransactionCategoryItem['scope'],
    coaAccountId: '',
  },
})

const filteredAccountOptions = computed(() => {
  const targetType = values.direction === 'INFLOW' ? 'REVENUE' : 'EXPENSE'
  return props.accounts
    .filter((acc) => acc.isActive && acc.isPosting && acc.type === targetType)
    .map((acc) => ({
      value: acc.id,
      label: `${acc.code} - ${acc.name}`,
    }))
})

let syncingForm = false

watch(
  () => values.direction,
  (nextDirection, prevDirection) => {
    if (
      !props.open ||
      syncingForm ||
      !prevDirection ||
      nextDirection === prevDirection ||
      props.accounts.length === 0
    ) {
      return
    }
    if (
      values.coaAccountId &&
      !filteredAccountOptions.value.some(
        (opt) => opt.value === values.coaAccountId,
      )
    ) {
      setFieldValue('coaAccountId', '')
    }
  },
)

watch(
  () => [props.open, props.editing] as const,
  async ([isOpen, editing]) => {
    if (!isOpen) return
    syncingForm = true
    resetForm({
      values: {
        code: editing?.code ?? '',
        name: editing?.name ?? '',
        direction: editing?.direction ?? 'INFLOW',
        scope: editing?.scope ?? 'GENERAL',
        coaAccountId: editing?.coaAccountId ?? '',
      },
    })
    await nextTick()
    syncingForm = false
  },
  { immediate: true },
)

const onSubmit = handleSubmit((form) => {
  if (props.editing) {
    emit('update', {
      fundId: props.fundId,
      categoryId: props.editing.id,
      data: {
        code: form.code.trim(),
        name: form.name.trim(),
        direction: form.direction,
        scope: form.scope,
        coaAccountId: form.coaAccountId,
      },
    })
    return
  }

  emit('create', {
    fundId: props.fundId,
    data: {
      code: form.code.trim(),
      name: form.name.trim(),
      direction: form.direction,
      scope: form.scope,
      coaAccountId: form.coaAccountId,
      isActive: true,
    },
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
      data-testid="category-form-dialog"
    >
      <DialogHeader standard>
        <DialogTitle>
          {{
            editing ? 'Ubah Kategori Transaksi' : 'Tambah Kategori Transaksi'
          }}
        </DialogTitle>
        <DialogDescription>
          Petakan kategori transaksi ke akun pendapatan atau beban pada COA.
        </DialogDescription>
      </DialogHeader>

      <form
        id="category-form"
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

          <CategoryFormFields
            :filtered-account-options="filteredAccountOptions"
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
