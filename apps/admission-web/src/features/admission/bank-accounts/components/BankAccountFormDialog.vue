<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { FormControl, toTypedSchema, useForm } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { computed, watch } from 'vue'
import { vDigits } from '@/shared/vDigits'
import AdmissionField from '../../shared/components/AdmissionField.vue'
import { bankAccountSchema } from '../schemas/bankAccountSchema'
import type { BankAccountDto, BankAccountFormPayload } from '../types'

const props = defineProps<{
  open: boolean
  account: BankAccountDto | null
  isSaving: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  save: [payload: BankAccountFormPayload]
}>()

const isEdit = computed(() => Boolean(props.account))

const { handleSubmit, resetForm } = useForm({
  validationSchema: toTypedSchema(bankAccountSchema),
  initialValues: {
    bankName: '',
    accountNumber: '',
    accountHolder: '',
    isActive: true,
  },
})

watch(
  () => [props.open, props.account] as const,
  ([isOpen, current]) => {
    if (!isOpen) return
    resetForm({
      values: {
        bankName: current?.bankName ?? '',
        accountNumber: current?.accountNumber ?? '',
        accountHolder: current?.accountHolder ?? '',
        isActive: current?.isActive ?? true,
      },
    })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((parsed) => {
  emit('save', {
    bankName: parsed.bankName.trim(),
    accountNumber: parsed.accountNumber.trim(),
    accountHolder: parsed.accountHolder.trim(),
    isActive: parsed.isActive,
  })
})
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>
          {{ isEdit ? 'Ubah Rekening' : 'Tambah Rekening' }}
        </DialogTitle>
        <DialogDescription>
          Rekening bank tujuan transfer biaya pendaftaran.
        </DialogDescription>
      </DialogHeader>
      <div class="min-h-0 flex-1 overflow-y-auto">
        <form
          id="bank-account-form"
          class="dialog-body space-y-2"
          @submit.prevent="onSubmit"
        >
          <AdmissionField
            v-slot="{ componentField }"
            name="bankName"
            label="Nama Bank"
            required
          >
            <FormControl>
              <Input
                v-bind="componentField"
                :disabled="isSaving"
              />
            </FormControl>
          </AdmissionField>

          <AdmissionField
            v-slot="{ componentField }"
            name="accountNumber"
            label="Nomor Rekening"
            required
          >
            <FormControl>
              <Input
                v-digits
                v-bind="componentField"
                inputmode="numeric"
                maxlength="30"
                :disabled="isSaving"
              />
            </FormControl>
          </AdmissionField>

          <AdmissionField
            v-slot="{ componentField }"
            name="accountHolder"
            label="Atas Nama"
            required
          >
            <FormControl>
              <Input
                v-bind="componentField"
                :disabled="isSaving"
              />
            </FormControl>
          </AdmissionField>

          <AdmissionField
            v-slot="{ rawValue, handleChange }"
            name="isActive"
            label="Status"
            required
          >
            <Select
              :model-value="String(rawValue === true)"
              :disabled="isSaving"
              @update:model-value="handleChange($event === 'true')"
            >
              <FormControl>
                <SelectTrigger class="w-full">
                  <SelectValue />
                </SelectTrigger>
              </FormControl>
              <SelectContent>
                <SelectItem value="true">Aktif</SelectItem>
                <SelectItem value="false">Nonaktif</SelectItem>
              </SelectContent>
            </Select>
          </AdmissionField>
        </form>
      </div>
      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          type="button"
          variant="outline"
          :disabled="isSaving"
          @click="emit('update:open', false)"
        >
          Batal
        </Button>
        <Button
          type="submit"
          form="bank-account-form"
          :disabled="isSaving"
        >
          {{ isSaving ? 'Menyimpan…' : 'Simpan' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
