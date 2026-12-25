<script setup lang="ts">
import { PageCard } from '@mts241alikhlash/ui'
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
} = useDashboard()
</script>

<template>
  <PageCard title="Dasbor">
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
        :count="approvalsQuery.data.value"
        :loading="approvalsQuery.isPending.value"
        :error="approvalsQuery.isError.value"
      />
    </div>
    <p
      v-else
      class="text-sm text-muted-foreground"
    >
      Belum ada ringkasan untuk akun ini.
    </p>
  </PageCard>
</template>
