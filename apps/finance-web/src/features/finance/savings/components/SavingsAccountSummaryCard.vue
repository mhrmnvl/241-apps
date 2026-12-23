<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { Badge } from '@mts241alikhlash/ui/badge'
import type { StudentSavingsTransactionsMeta } from '../../shared/types'

defineProps<{
  accountMeta: StudentSavingsTransactionsMeta
}>()
</script>

<template>
  <dl
    data-testid="savings-account-summary"
    class="flex shrink-0 flex-wrap items-start justify-between gap-x-6 gap-y-2 rounded-md border bg-muted/30 px-4 py-2"
  >
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">NIS</dt>
      <dd class="font-medium tabular-nums">
        {{ accountMeta.studentNis || '-' }}
      </dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Nama Santri</dt>
      <dd class="font-medium">
        {{ accountMeta.studentName || accountMeta.userId }}
      </dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Status Rekening</dt>
      <dd>
        <Badge :variant="accountMeta.isActive ? 'success' : 'secondary'">
          {{ accountMeta.isActive ? 'Aktif' : 'Nonaktif' }}
        </Badge>
      </dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Saldo Saat Ini</dt>
      <dd class="font-semibold tabular-nums">
        {{ formatRupiah(accountMeta.currentBalance) }}
      </dd>
    </div>
  </dl>
</template>
