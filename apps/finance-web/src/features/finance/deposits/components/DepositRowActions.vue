<script setup lang="ts">
import { Check, Pencil, Printer, Send, X } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import type { CashierDepositItem } from '../../shared/types'

defineProps<{
  deposit: CashierDepositItem
  canCreate: boolean
  canApprove: boolean
  submitPending: boolean
  receivePending: boolean
}>()

const emit = defineEmits<{
  print: [deposit: CashierDepositItem]
  edit: [deposit: CashierDepositItem]
  submit: [deposit: CashierDepositItem]
  receive: [deposit: CashierDepositItem]
  reject: [deposit: CashierDepositItem]
}>()
</script>

<template>
  <div class="flex flex-wrap items-center justify-end gap-1.5">
    <Button
      type="button"
      variant="outline"
      size="sm"
      :data-testid="`print-deposit-button-${deposit.id}`"
      @click="emit('print', deposit)"
    >
      <Printer aria-hidden="true" />
      Pengantar
    </Button>
    <Button
      v-if="
        canCreate &&
        (deposit.status === 'DRAFT' || deposit.status === 'REJECTED')
      "
      type="button"
      variant="outline"
      size="sm"
      :data-testid="`edit-deposit-button-${deposit.id}`"
      @click="emit('edit', deposit)"
    >
      <Pencil aria-hidden="true" />
      Revisi
    </Button>
    <Button
      v-if="canCreate && deposit.status === 'DRAFT'"
      type="button"
      size="sm"
      :disabled="submitPending"
      :data-testid="`submit-deposit-button-${deposit.id}`"
      @click="emit('submit', deposit)"
    >
      <Send aria-hidden="true" />
      Ajukan
    </Button>
    <Button
      v-if="canApprove && deposit.status === 'SUBMITTED'"
      type="button"
      size="sm"
      :disabled="receivePending"
      :data-testid="`receive-deposit-button-${deposit.id}`"
      @click="emit('receive', deposit)"
    >
      <Check aria-hidden="true" />
      Terima
    </Button>
    <Button
      v-if="canApprove && deposit.status === 'SUBMITTED'"
      type="button"
      variant="destructive"
      size="sm"
      :data-testid="`reject-deposit-button-${deposit.id}`"
      @click="emit('reject', deposit)"
    >
      <X aria-hidden="true" />
      Tolak
    </Button>
  </div>
</template>
