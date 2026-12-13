<script setup lang="ts">
import { useId } from 'vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { Label } from '@mts241alikhlash/ui/label'

defineProps<{
  checked: boolean
  disabled?: boolean
}>()

const emit = defineEmits<{
  'update:checked': [value: boolean]
}>()

const openingBalanceId = useId()
</script>

<template>
  <div class="space-y-2">
    <div class="flex items-start gap-2 rounded-md border px-3 py-2">
      <Checkbox
        :id="openingBalanceId"
        :model-value="checked"
        :disabled="disabled"
        data-testid="deposit-opening-balance-checkbox"
        @update:model-value="(val) => emit('update:checked', Boolean(val))"
      />
      <div class="space-y-0.5">
        <Label :for="openingBalanceId">
          Catat sebagai Saldo Awal Tabungan (Migrasi Historis)
        </Label>
        <p class="text-control text-muted-foreground">
          Gunakan hanya untuk saldo awal historis agar tidak tercatat ganda di
          Saldo Awal Akuntansi.
        </p>
      </div>
    </div>

    <Alert
      v-if="checked"
      data-testid="savings-opening-balance-note"
    >
      <AlertDescription>
        Saldo awal tabungan dicatat sebagai mutasi OPENING_BALANCE pada
        subledger santri. Pastikan kas tabungan ini tidak dicatat ganda melalui
        menu Saldo Awal Akuntansi.
      </AlertDescription>
    </Alert>
  </div>
</template>
