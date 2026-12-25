<script setup lang="ts">
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import { RotateCcw } from '@lucide/vue'
import { ActionTrail } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Badge } from '@mts241alikhlash/ui/badge'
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
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import {
  JOURNAL_SOURCE_TYPE_LABELS,
  JOURNAL_STATUS_LABELS,
  SUBLEDGER_REVERSAL_BLOCKED_SOURCES,
} from '../../shared/config'
import { computeDebitCreditTotals } from '../../shared/format'
import type {
  AccountItem,
  FundItem,
  JournalEntryItem,
} from '../../shared/types'
import { isJournalReversalBlocked } from './journalColumns'
import JournalDetailLinesTable from './JournalDetailLinesTable.vue'

const props = defineProps<{
  open: boolean
  entry: JournalEntryItem | null
  loading?: boolean
  accountsById: ReadonlyMap<string, AccountItem>
  fundsById: ReadonlyMap<string, FundItem>
  canManage: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  reverse: [entry: JournalEntryItem]
}>()

const isSubledger = computed(
  () =>
    props.entry !== null &&
    SUBLEDGER_REVERSAL_BLOCKED_SOURCES.has(props.entry.sourceType),
)

const isAlreadyReversed = computed(
  () =>
    props.entry !== null &&
    (props.entry.status === 'REVERSED' ||
      Boolean(props.entry.reversedByEntryId)),
)

const totals = computed(() =>
  computeDebitCreditTotals(props.entry?.lines ?? []),
)
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent
      size="xl"
      data-testid="journal-detail-dialog"
    >
      <DialogHeader standard>
        <DialogTitle>
          Detail Jurnal {{ entry?.entryNumber ?? '' }}
        </DialogTitle>
        <DialogDescription>
          Rincian baris debit dan kredit serta sumber jurnal akuntansi.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-4">
        <div
          v-if="loading"
          class="space-y-2"
        >
          <Skeleton class="h-12 w-full" />
          <Skeleton class="h-32 w-full" />
        </div>

        <template v-else-if="entry">
          <dl
            class="flex flex-wrap items-start justify-between gap-x-6 gap-y-2 rounded-md border bg-muted/30 px-4 py-2"
          >
            <div class="flex flex-col gap-0.5">
              <dt class="text-control text-muted-foreground">No. Jurnal</dt>
              <dd class="font-medium tabular-nums">{{ entry.entryNumber }}</dd>
            </div>
            <div class="flex flex-col gap-0.5">
              <dt class="text-control text-muted-foreground">Tanggal</dt>
              <dd class="font-medium tabular-nums">
                {{ formatDate(entry.entryDate) }}
              </dd>
            </div>
            <div class="flex flex-col gap-0.5">
              <dt class="text-control text-muted-foreground">Sumber</dt>
              <dd class="font-medium">
                {{ JOURNAL_SOURCE_TYPE_LABELS[entry.sourceType] }}
              </dd>
            </div>
            <div class="flex flex-col gap-0.5">
              <dt class="text-control text-muted-foreground">Status</dt>
              <dd>
                <Badge
                  :variant="entry.status === 'POSTED' ? 'success' : 'secondary'"
                >
                  {{ JOURNAL_STATUS_LABELS[entry.status] }}
                </Badge>
              </dd>
            </div>
          </dl>

          <p class="font-medium">{{ entry.description }}</p>

          <ActionTrail
            :actions="[['Dicatat', entry.createdByName, entry.createdAt]]"
          />

          <Alert v-if="isSubledger">
            <AlertDescription>
              Jurnal ini berasal dari transaksi subledger ({{
                JOURNAL_SOURCE_TYPE_LABELS[entry.sourceType]
              }}). Gunakan fitur Batalkan (Void) pada menu Kas Harian atau
              Pindah Kas &amp; Pos untuk membatalkannya.
            </AlertDescription>
          </Alert>

          <Alert v-else-if="isAlreadyReversed">
            <AlertDescription>
              Jurnal ini sudah dibalik dan tidak dapat dibalik ulang.
            </AlertDescription>
          </Alert>

          <JournalDetailLinesTable
            :lines="entry.lines"
            :accounts-by-id="accountsById"
            :funds-by-id="fundsById"
            :total-debit="totals.totalDebit"
            :total-credit="totals.totalCredit"
          />
        </template>
      </DialogBody>

      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          type="button"
          variant="outline"
          data-testid="close-journal-detail"
          @click="emit('update:open', false)"
        >
          Tutup
        </Button>

        <Button
          v-if="canManage && entry"
          type="button"
          variant="destructive"
          :disabled="isJournalReversalBlocked(entry)"
          data-testid="reverse-journal-button"
          @click="emit('reverse', entry)"
        >
          <RotateCcw aria-hidden="true" />
          Balik Jurnal
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
