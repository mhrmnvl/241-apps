<script setup lang="ts">
import {
  formatDate,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from '@mts241alikhlash/ui/table'
import {
  ADMISSION_PAYMENT_STATUS_LABELS,
  ADMISSION_PAYMENT_STATUS_VARIANTS,
} from '../../shared/config'
import type { AdmissionPaymentIntegrationItem } from '../../shared/types'

defineProps<{
  payments: AdmissionPaymentIntegrationItem[]
  selectedIds: string[]
  allPostableSelected: boolean
  hasPostable: boolean
  isPending: boolean
  canPost: boolean
  posting: boolean
}>()

const emit = defineEmits<{
  toggleAll: [checked: boolean]
  toggleOne: [paymentId: string, checked: boolean]
}>()

function isPostable(item: AdmissionPaymentIntegrationItem): boolean {
  return (
    item.status === 'VERIFIED' && item.amount > 0 && !item.importedJournalId
  )
}
</script>

<template>
  <Card gap="none">
    <CardHeader standard>
      <div class="flex flex-wrap items-center justify-between gap-2">
        <CardTitle size="md">Daftar Pembayaran PPDB</CardTitle>
        <p class="text-xs text-muted-foreground">
          Hanya pembayaran Terverifikasi dengan nominal lebih dari Rp 0 yang
          dapat diposting.
        </p>
      </div>
    </CardHeader>
    <CardContent variant="standard">
      <p
        v-if="isPending"
        class="py-6 text-center text-sm text-muted-foreground"
      >
        Memuat antrean pembayaran PPDB...
      </p>

      <p
        v-else-if="payments.length === 0"
        class="py-6 text-center text-sm text-muted-foreground"
      >
        Belum ada pembayaran PPDB yang tersedia di antrean.
      </p>

      <div
        v-else
        class="overflow-x-auto"
      >
        <Table>
          <TableHeader>
            <TableRow>
              <TableHead class="w-10">
                <Checkbox
                  :model-value="allPostableSelected"
                  :disabled="!hasPostable || !canPost || posting"
                  aria-label="Pilih semua pembayaran PPDB siap posting"
                  @update:model-value="(val) => emit('toggleAll', Boolean(val))"
                />
              </TableHead>
              <TableHead>No. Pendaftaran &amp; Pendaftar</TableHead>
              <TableHead>Gelombang</TableHead>
              <TableHead>Status PPDB</TableHead>
              <TableHead>Tanggal</TableHead>
              <TableHead class="text-right">Nominal</TableHead>
              <TableHead>Jurnal &amp; Catatan</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            <TableRow
              v-for="item in payments"
              :key="item.paymentId"
            >
              <TableCell>
                <Checkbox
                  :model-value="selectedIds.includes(item.paymentId)"
                  :disabled="!isPostable(item) || !canPost || posting"
                  :data-testid="`admission-select-${item.paymentId}`"
                  :aria-label="`Pilih ${item.registrationNumber}`"
                  @update:model-value="
                    (val) => emit('toggleOne', item.paymentId, Boolean(val))
                  "
                />
              </TableCell>
              <TableCell>
                <div class="font-medium text-foreground">
                  {{ item.applicantName }}
                </div>
                <div class="text-xs text-muted-foreground tabular-nums">
                  {{ item.registrationNumber }}
                </div>
              </TableCell>
              <TableCell>{{ item.waveName }}</TableCell>
              <TableCell>
                <div class="flex flex-wrap items-center gap-2">
                  <Badge
                    :variant="ADMISSION_PAYMENT_STATUS_VARIANTS[item.status]"
                  >
                    {{ ADMISSION_PAYMENT_STATUS_LABELS[item.status] }}
                  </Badge>
                  <Badge
                    v-if="item.statusMismatch"
                    variant="destructive"
                    :data-testid="`admission-mismatch-badge-${item.paymentId}`"
                  >
                    Status Tidak Sinkron
                  </Badge>
                </div>
              </TableCell>
              <TableCell class="tabular-nums">
                {{ formatDate(item.transferDate ?? item.verifiedAt) }}
              </TableCell>
              <TableCell class="text-right font-medium tabular-nums">
                {{ formatRupiah(item.amount) }}
              </TableCell>
              <TableCell>
                <div
                  v-if="item.importedEntryNumber"
                  class="space-y-1 text-xs"
                >
                  <div class="font-medium tabular-nums">
                    {{ item.importedEntryNumber }}
                  </div>
                  <p
                    v-if="item.statusMismatch"
                    class="text-destructive"
                  >
                    Sudah diposting, status kini bukan Terverifikasi. Lakukan
                    jurnal balik manual bila dibatalkan.
                  </p>
                </div>
                <span
                  v-else-if="item.amount <= 0"
                  class="text-xs text-muted-foreground"
                >
                  Nominal Rp 0 (tidak diposting)
                </span>
                <span
                  v-else-if="item.status !== 'VERIFIED'"
                  class="text-xs text-muted-foreground"
                >
                  Menunggu verifikasi PPDB
                </span>
                <span
                  v-else
                  class="text-xs text-muted-foreground"
                >
                  Siap diposting
                </span>
              </TableCell>
            </TableRow>
          </TableBody>
        </Table>
      </div>
    </CardContent>
  </Card>
</template>
