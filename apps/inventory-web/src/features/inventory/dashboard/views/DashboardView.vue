<script setup lang="ts">
import { Card, CardContent } from '@mts241alikhlash/ui/card'
import AssetSummaryCard from '../components/AssetSummaryCard.vue'
import LoanSummaryCard from '../components/LoanSummaryCard.vue'
import PendingApprovalsCard from '../components/PendingApprovalsCard.vue'
import { useDashboard } from '../composables/useDashboard'

const {
  canViewAssets,
  canViewLoans,
  canViewApprovals,
  hasAnyCard,
  assetsQuery,
  loansQuery,
  approvalsQuery,
  pendingApprovalsCount,
} = useDashboard()
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col space-y-4">
    <div
      v-if="hasAnyCard"
      class="grid gap-4 md:grid-cols-2 xl:grid-cols-3"
    >
      <AssetSummaryCard
        v-if="canViewAssets"
        :data="assetsQuery.data.value"
        :loading="assetsQuery.isPending.value"
        :error="assetsQuery.isError.value"
      />
      <LoanSummaryCard
        v-if="canViewLoans"
        :data="loansQuery.data.value"
        :loading="loansQuery.isPending.value"
        :error="loansQuery.isError.value"
      />
      <PendingApprovalsCard
        v-if="canViewApprovals"
        :count="pendingApprovalsCount"
        :loading="approvalsQuery.isPending.value"
        :error="approvalsQuery.isError.value"
      />
    </div>
    <Card v-else>
      <CardContent variant="standard">
        <p class="text-sm text-muted-foreground">
          Belum ada ringkasan untuk akun ini.
        </p>
      </CardContent>
    </Card>
  </div>
</template>
