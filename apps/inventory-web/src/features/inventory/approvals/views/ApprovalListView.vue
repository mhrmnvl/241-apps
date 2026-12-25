<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import ApprovalActionDialog from '../components/ApprovalActionDialog.vue'
import { createApprovalColumns } from '../components/approvalColumns'
import { useApprovals } from '../composables/useApprovals'
import type { ApproveActionInput, PendingApproval } from '../types'

const { can } = useRoleGuard()
const canProcess = computed(() => can('inventory-approvals.update'))

const {
  page,
  pageSize,
  approvals,
  totalItems,
  isPending,
  isFetching,
  loadError,
  refetch,
  processMutation,
} = useApprovals()

const isDialogOpen = ref(false)
const selectedApproval = ref<PendingApproval | null>(null)

function openInspect(approval: PendingApproval) {
  selectedApproval.value = approval
  isDialogOpen.value = true
}

async function handleProcess(payload: {
  id: string
  data: ApproveActionInput
}) {
  try {
    await processMutation.mutateAsync(payload)
    isDialogOpen.value = false
  } catch {
    return
  }
}

const columns = computed(() =>
  createApprovalColumns({
    rowOffset: (page.value - 1) * pageSize.value,
    canProcess: canProcess.value,
    onInspect: openInspect,
  }),
)
</script>

<template>
  <PageCard title="Daftar Persetujuan">
    <ServiceUnavailable
      v-if="loadError"
      subject="Daftar persetujuan"
      :message="loadError"
      :retry="() => void refetch()"
      :is-retrying="isFetching"
    />

    <DataTable
      v-else
      mobile="cards"
      :columns="columns"
      :data="approvals"
      :total-items="totalItems"
      :page="page"
      :page-size="pageSize"
      :is-loading="isPending"
      item-label="persetujuan"
      @update:page="page = $event"
      @update:page-size="pageSize = $event"
    >
      <template #empty>
        <DataTableEmpty message="Tidak ada pengajuan yang menunggu." />
      </template>
    </DataTable>

    <template #dialogs>
      <ApprovalActionDialog
        v-model:open="isDialogOpen"
        :approval="selectedApproval"
        :is-submitting="processMutation.isPending.value"
        :can-process="canProcess"
        @process="void handleProcess($event)"
      />
    </template>
  </PageCard>
</template>
