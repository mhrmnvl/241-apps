<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { DataTable } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import ApprovalActionDialog from '../components/ApprovalActionDialog.vue'
import { createApprovalColumns } from '../components/approvalColumns'
import { useApprovals } from '../composables/useApprovals'
import type { ApproveActionInput, PendingApproval } from '../types'

const { can } = useRoleGuard()
const canProcess = computed(() => can('inventory-approvals.update'))

const { approvals, isPending, loadError, refetch, processMutation } =
  useApprovals()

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
    canProcess: canProcess.value,
    onInspect: openInspect,
  }),
)
</script>

<template>
  <div class="space-y-6 px-4 pb-4 pt-1 sm:px-6 sm:pb-6 sm:pt-2">
    <Card gap="none">
      <CardHeader standard>
        <div>
          <CardTitle size="lg">Daftar Persetujuan</CardTitle>
          <p class="mt-1 text-sm text-muted-foreground">
            Periksa dan proses pengajuan peminjaman aset logistik sekolah.
          </p>
        </div>
      </CardHeader>

      <CardContent variant="standard">
        <div class="space-y-4">
          <Alert
            v-if="loadError"
            variant="destructive"
          >
            <AlertTitle>Gagal Memuat Daftar Persetujuan</AlertTitle>
            <AlertDescription class="flex items-center justify-between gap-4">
              <span>{{ loadError }}</span>
              <Button
                type="button"
                variant="outline"
                size="sm"
                @click="void refetch()"
              >
                Coba Lagi
              </Button>
            </AlertDescription>
          </Alert>

          <DataTable
            :columns="columns"
            :data="approvals"
            :is-loading="isPending"
            item-label="persetujuan"
          />
        </div>
      </CardContent>
    </Card>

    <ApprovalActionDialog
      v-model:open="isDialogOpen"
      :approval="selectedApproval"
      :is-submitting="processMutation.isPending.value"
      :can-process="canProcess"
      @process="void handleProcess($event)"
    />
  </div>
</template>
