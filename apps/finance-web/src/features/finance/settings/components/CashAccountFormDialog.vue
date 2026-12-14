<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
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
import type { AcceptableValue } from '@mts241alikhlash/ui/select'
import type {
  AccountItem,
  CashAccountItem,
  CreateCashAccountPayload,
  UpdateCashAccountPayload,
} from '../../shared/types'
import {
  BANK_OPTIONS,
  OTHER_BANK,
  buildAvailableCashCoaOptions,
  cashAccountFormSchema,
} from '../schemas/accountSchema'
import CashAccountBankFields from './CashAccountBankFields.vue'
import CashAccountFormFields from './CashAccountFormFields.vue'

const props = defineProps<{
  open: boolean
  accounts: AccountItem[]
  cashAccounts: CashAccountItem[]
  editing: CashAccountItem | null
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  create: [payload: CreateCashAccountPayload]
  update: [payload: { id: string; data: UpdateCashAccountPayload }]
}>()

const { handleSubmit, resetForm, values, setFieldValue } = useForm({
  validationSchema: cashAccountFormSchema,
  initialValues: {
    code: '',
    name: '',
    type: 'CASH' as CashAccountItem['type'],
    coaAccountId: '',
    bankName: '',
    accountNumber: '',
    accountHolder: '',
    isDefault: false,
  },
})

const availableCashCoaOptions = computed(() =>
  buildAvailableCashCoaOptions(props.accounts, props.cashAccounts),
)

const selectedBank = ref<string>('')

function handleBankSelect(value: AcceptableValue) {
  const next = typeof value === 'string' ? value : ''
  selectedBank.value = next
  if (!next) {
    setFieldValue('bankName', '', false)
    return
  }
  if (next === OTHER_BANK) {
    if (
      (BANK_OPTIONS as readonly string[]).includes(values.bankName) ||
      !values.bankName
    ) {
      setFieldValue('bankName', '', false)
    }
    void nextTick(() => {
      requestAnimationFrame(() => {
        document.getElementById('cash-bank-custom-input')?.focus()
      })
    })
    return
  }
  setFieldValue('bankName', next, false)
}

watch(
  () => [props.open, props.editing] as const,
  ([isOpen, editing]) => {
    if (!isOpen) return
    const initialBank = editing?.bankName?.trim() ?? ''
    if (!initialBank) {
      selectedBank.value = ''
    } else if ((BANK_OPTIONS as readonly string[]).includes(initialBank)) {
      selectedBank.value = initialBank
    } else {
      selectedBank.value = OTHER_BANK
    }
    resetForm({
      values: {
        code: editing?.code ?? '',
        name: editing?.name ?? '',
        type: editing?.type ?? 'CASH',
        coaAccountId: editing?.coaAccountId ?? '',
        bankName: editing?.bankName ?? '',
        accountNumber: editing?.accountNumber ?? '',
        accountHolder: editing?.accountHolder ?? '',
        isDefault: editing?.isDefault ?? false,
      },
    })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((form) => {
  const bankName = form.bankName.trim() || null
  const accountNumber = form.accountNumber.trim() || null
  const accountHolder = form.accountHolder.trim() || null

  if (props.editing) {
    emit('update', {
      id: props.editing.id,
      data: {
        code: form.code.trim(),
        name: form.name.trim(),
        type: form.type,
        bankName,
        accountNumber,
        accountHolder,
        isDefault: form.isDefault,
      },
    })
    return
  }

  emit('create', {
    code: form.code.trim(),
    name: form.name.trim(),
    type: form.type,
    coaAccountId: form.coaAccountId || null,
    bankName,
    accountNumber,
    accountHolder,
    isDefault: form.isDefault,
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
      data-testid="cash-account-form-dialog"
      @open-auto-focus.prevent
    >
      <DialogHeader standard>
        <DialogTitle>
          {{ editing ? 'Ubah Akun Kas & Bank' : 'Tambah Akun Kas & Bank' }}
        </DialogTitle>
        <DialogDescription>
          Kelola akun kas tunai atau rekening bank beserta akun COA 11xx
          terkait.
        </DialogDescription>
      </DialogHeader>

      <form
        id="cash-account-form"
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

          <CashAccountFormFields
            :is-editing="Boolean(editing)"
            :available-cash-coa-options="availableCashCoaOptions"
            :submitting="submitting"
          />

          <CashAccountBankFields
            :bank-options="BANK_OPTIONS"
            :other-bank-value="OTHER_BANK"
            :selected-bank="selectedBank"
            :is-default="Boolean(values.isDefault)"
            :submitting="submitting"
            @select-bank="handleBankSelect"
            @update:is-default="(val) => setFieldValue('isDefault', val)"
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
