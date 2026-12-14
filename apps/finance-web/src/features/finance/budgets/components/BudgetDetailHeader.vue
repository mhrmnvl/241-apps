<script setup lang="ts">
import {
  CheckCircle2,
  Download,
  GitBranchPlus,
  Pencil,
  Printer,
} from '@lucide/vue'
import { BackButton } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { CardHeader, CardTitle } from '@mts241alikhlash/ui/card'
import type { BudgetPlanItem } from '../../shared/types'

defineProps<{
  plan: BudgetPlanItem | undefined
  showActions: boolean
  canManage: boolean
  canApprove: boolean
  canExport: boolean
  revising: boolean
  exporting: boolean
}>()

const emit = defineEmits<{
  back: []
  edit: []
  approve: []
  revise: []
  print: []
  exportExcel: []
}>()
</script>

<template>
  <CardHeader
    standard
    class="no-print"
  >
    <div class="flex min-w-0 items-center gap-3">
      <BackButton
        label="Kembali ke Anggaran RAPBM"
        @click="emit('back')"
      />
      <CardTitle size="lg">
        {{ plan ? plan.name : 'Detail Anggaran RAPBM' }}
      </CardTitle>
    </div>

    <div
      v-if="showActions && plan"
      class="flex shrink-0 flex-wrap items-center gap-2"
    >
      <Button
        v-if="canManage && plan.status === 'DRAFT'"
        type="button"
        variant="outline"
        data-testid="budget-edit-button"
        @click="emit('edit')"
      >
        <Pencil aria-hidden="true" />
        Edit Draf
      </Button>
      <Button
        v-if="canApprove && plan.status === 'DRAFT'"
        type="button"
        data-testid="budget-approve-button"
        @click="emit('approve')"
      >
        <CheckCircle2 aria-hidden="true" />
        Setujui RAPBM
      </Button>
      <Button
        v-if="canManage && plan.status === 'APPROVED'"
        type="button"
        variant="outline"
        :disabled="revising"
        data-testid="budget-revise-button"
        @click="emit('revise')"
      >
        <GitBranchPlus aria-hidden="true" />
        Buat Revisi Baru
      </Button>
      <Button
        type="button"
        variant="outline"
        data-testid="print-budget-realization-button"
        @click="emit('print')"
      >
        <Printer aria-hidden="true" />
        Cetak
      </Button>
      <Button
        v-if="canExport"
        type="button"
        :disabled="exporting"
        data-testid="export-budget-realization-button"
        @click="emit('exportExcel')"
      >
        <Download aria-hidden="true" />
        {{ exporting ? 'Mengunduh...' : 'Unduh Excel' }}
      </Button>
    </div>
  </CardHeader>
</template>
