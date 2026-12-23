<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { CheckCircle2 } from '@lucide/vue'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import { DialogBody, DialogFooter } from '@mts241alikhlash/ui/dialog'
import type { BulkSppResult } from '../../shared/types'

defineProps<{
  result: BulkSppResult
}>()

const emit = defineEmits<{
  resetResult: []
  close: []
}>()
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <DialogBody
      class="space-y-4"
      data-testid="bulk-spp-result"
    >
      <Alert>
        <CheckCircle2 aria-hidden="true" />
        <AlertTitle>Generate SPP Selesai</AlertTitle>
        <AlertDescription>
          {{ result.createdCount }} tagihan berhasil diterbitkan dan
          {{ result.skippedCount }} santri dilewati karena sudah tertagih pada
          periode tersebut.
        </AlertDescription>
      </Alert>

      <div
        v-if="result.bills.length > 0"
        class="max-h-60 space-y-1.5 overflow-y-auto rounded-md border p-3"
      >
        <p class="font-medium text-foreground">Tagihan Baru:</p>
        <div
          v-for="bill in result.bills"
          :key="bill.id"
          class="flex items-center justify-between text-control"
        >
          <span class="tabular-nums">
            {{ bill.billNumber }} - {{ bill.payerNameSnapshot }}
          </span>
          <span class="font-medium tabular-nums">
            {{ formatRupiah(bill.remainingAmount) }}
          </span>
        </div>
      </div>
    </DialogBody>

    <DialogFooter
      standard
      class="justify-between"
    >
      <Button
        type="button"
        variant="outline"
        @click="emit('resetResult')"
      >
        Generate Periode Lain
      </Button>
      <Button
        type="button"
        @click="emit('close')"
      >
        Tutup
      </Button>
    </DialogFooter>
  </div>
</template>
