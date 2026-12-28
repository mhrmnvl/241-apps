<script setup lang="ts">
import { ClipboardCheck } from '@lucide/vue'
import { RouterLink } from 'vue-router'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'

defineProps<{
  pendingApprovalCount: number
}>()
</script>

<template>
  <Card
    gap="none"
    data-testid="pending-approvals-alert"
    :class="
      pendingApprovalCount > 0
        ? 'border-warning/30 bg-warning-soft'
        : 'border-border'
    "
  >
    <CardHeader standard>
      <div class="flex min-w-0 items-center gap-2">
        <ClipboardCheck
          class="size-4 shrink-0 text-warning"
          aria-hidden="true"
        />
        <CardTitle size="md">Persetujuan Pengeluaran</CardTitle>
      </div>
      <Badge :variant="pendingApprovalCount > 0 ? 'warning' : 'secondary'">
        {{ pendingApprovalCount }} pengajuan
      </Badge>
    </CardHeader>
    <CardContent
      variant="standard"
      class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between"
    >
      <p class="text-control text-foreground">
        {{
          pendingApprovalCount > 0
            ? `${pendingApprovalCount} transaksi pengeluaran kas menunggu persetujuan Anda.`
            : 'Tidak ada pengajuan pengeluaran kas yang menunggu persetujuan.'
        }}
      </p>
      <Button
        as-child
        variant="outline"
        class="shrink-0"
      >
        <RouterLink to="/approvals">Buka Persetujuan Keluar</RouterLink>
      </Button>
    </CardContent>
  </Card>
</template>
