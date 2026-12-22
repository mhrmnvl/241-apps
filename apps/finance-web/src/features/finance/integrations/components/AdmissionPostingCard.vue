<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { useId } from 'vue'
import { CheckCircle2, RefreshCw } from '@lucide/vue'
import { AppCombobox, DatePicker } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'

defineProps<{
  cashAccountOptions: { value: string; label: string }[]
  selectedCount: number
  selectedTotal: number
  isPending: boolean
  canPost: boolean
  posting: boolean
  canSubmit: boolean
}>()

const cashAccountId = defineModel<string>('cashAccountId', { required: true })
const transactionDate = defineModel<string>('transactionDate', {
  required: true,
})

const emit = defineEmits<{
  refresh: []
  post: []
}>()

const cashSelectId = useId()
const dateInputId = useId()
</script>

<template>
  <Card gap="none">
    <CardHeader standard>
      <div
        class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between"
      >
        <CardTitle size="md">Tujuan Kas &amp; Tanggal Posting PPDB</CardTitle>
        <Button
          type="button"
          variant="outline"
          :disabled="isPending"
          @click="emit('refresh')"
        >
          <RefreshCw aria-hidden="true" />
          Muat Ulang Antrean
        </Button>
      </div>
    </CardHeader>
    <CardContent variant="standard">
      <div class="grid gap-4 md:grid-cols-3 md:items-end">
        <FloatingLabelField
          label="Akun Kas Penerima (Pos PPDB)"
          :for="cashSelectId"
          required
          floating
        >
          <AppCombobox
            :id="cashSelectId"
            v-model="cashAccountId"
            :options="cashAccountOptions"
            placeholder="Pilih akun kas..."
            :disabled="!canPost || posting"
            data-testid="admission-cash-account-select"
          />
        </FloatingLabelField>

        <FloatingLabelField
          label="Tanggal Posting Jurnal"
          :for="dateInputId"
          required
          floating
        >
          <DatePicker
            :id="dateInputId"
            v-model="transactionDate"
            :disabled="!canPost || posting"
            data-testid="admission-date-input"
          />
        </FloatingLabelField>

        <div
          class="flex flex-wrap items-center justify-between gap-3 rounded-md border bg-muted/30 px-3 py-2"
        >
          <div>
            <p class="text-xs text-muted-foreground">
              Dipilih: {{ selectedCount }} item
            </p>
            <p class="text-sm font-semibold tabular-nums">
              {{ formatRupiah(selectedTotal) }}
            </p>
          </div>
          <Button
            type="button"
            :disabled="!canSubmit"
            data-testid="post-admission-button"
            @click="emit('post')"
          >
            <CheckCircle2 aria-hidden="true" />
            {{ posting ? 'Memposting...' : 'Posting Terpilih' }}
          </Button>
        </div>
      </div>
    </CardContent>
  </Card>
</template>
