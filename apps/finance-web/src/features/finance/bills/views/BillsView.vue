<script setup lang="ts">
import { computed } from 'vue'
import { useRouter } from 'vue-router'
import { Download, Layers, Plus } from '@lucide/vue'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import FinanceFilterDialog from '../../shared/components/FinanceFilterDialog.vue'
import type { StudentBillItem } from '../../shared/types'
import { createBillColumns } from '../components/billColumns'
import BillFilterFields from '../components/BillFilterFields.vue'
import BillsTable from '../components/BillsTable.vue'
import BulkSppDialog from '../components/BulkSppDialog.vue'
import IssueBillDialog from '../components/IssueBillDialog.vue'
import { useBills } from '../composables/useBills'
import {
  exportBillsToCsv,
  useBillsDialogs,
} from '../composables/useBillsDialogs'

const router = useRouter()
const state = useBills()

const dialogs = useBillsDialogs({
  issueBill: (payload) => state.issueMutation.mutateAsync(payload),
  runBulkSpp: (payload) => state.bulkSppMutation.mutateAsync(payload),
})

function openDetail(row: StudentBillItem) {
  void router.push(`/bills/${row.id}`)
}

function openPay(row: StudentBillItem) {
  void router.push({
    name: 'finance-payments-new',
    query: { payerUserId: row.payerUserId, payerKind: row.payerKind },
  })
}

const columns = computed(() =>
  createBillColumns({
    onView: openDetail,
    canPay: state.canCreatePayment.value,
    onPay: openPay,
    gradeByUserId: state.gradeNameByUserId.value,
  }),
)
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Tagihan &amp; Tunggakan</CardTitle>
        <div class="flex shrink-0 flex-wrap items-center gap-2">
          <Button
            v-if="state.canRead.value && state.bills.value.length > 0"
            type="button"
            variant="outline"
            data-testid="export-bills-button"
            @click="
              exportBillsToCsv(state.bills.value, state.gradeNameByUserId.value)
            "
          >
            <Download aria-hidden="true" />
            Unduh Excel
          </Button>
          <Button
            v-if="state.canCreate.value"
            type="button"
            data-testid="issue-bill-button"
            @click="dialogs.openIssueDialog"
          >
            <Plus aria-hidden="true" />
            Terbitkan Tagihan
          </Button>
          <Button
            v-if="state.canCreate.value"
            type="button"
            variant="outline"
            data-testid="bulk-spp-button"
            @click="dialogs.openBulkDialog"
          >
            <Layers aria-hidden="true" />
            Generate SPP Massal
          </Button>
        </div>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <Alert
          v-if="!state.canRead.value"
          class="shrink-0"
          data-testid="bills-no-read-alert"
        >
          <AlertTitle>Akses daftar tagihan tidak tersedia</AlertTitle>
          <AlertDescription>
            Anda belum memiliki izin membaca daftar tagihan santri
            (finance-bills.read).
          </AlertDescription>
        </Alert>

        <Alert
          v-else-if="state.isError.value"
          variant="destructive"
          role="alert"
          class="shrink-0"
        >
          <AlertTitle>Gagal memuat daftar tagihan</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>
              Terjadi gangguan saat mengambil daftar tagihan dan tunggakan.
            </span>
            <Button
              type="button"
              variant="outline"
              @click="() => void state.refetch()"
            >
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

        <BillsTable
          v-else
          v-model:page="state.page.value"
          v-model:page-size="state.pageSize.value"
          v-model:sort="state.sort.value"
          v-model:fund-filter="state.fundFilter.value"
          v-model:academic-year-filter="state.academicYearFilter.value"
          v-model:grade-filter="state.gradeFilter.value"
          v-model:status-filter="state.statusFilter.value"
          v-model:overdue-only-filter="state.overdueOnlyFilter.value"
          v-model:opening-balance-filter="state.openingBalanceFilter.value"
          v-model:search="state.search.value"
          :columns="columns"
          :bills="state.bills.value"
          :is-pending="state.isPending.value"
          :total-items="state.totalItems.value"
          :funds="state.funds.value"
          :academic-years="state.academicYears.value"
          :grades="state.grades.value"
          :active-filters-count="state.activeFiltersCount.value"
          @open-filter="dialogs.filterOpen.value = true"
          @reset-filters="state.resetFilters"
          @row-click="openDetail"
        />
      </CardContent>
      <CardFooter plain />
    </Card>

    <FinanceFilterDialog
      v-model:open="dialogs.filterOpen.value"
      title="Filter Tagihan & Tunggakan"
      description="Saring daftar tagihan berdasarkan pos dana, tahun ajaran, status, jatuh tempo, dan saldo awal."
      @reset="state.resetFilters"
    >
      <BillFilterFields
        v-model:fund-id="state.fundFilter.value"
        v-model:academic-year-id="state.academicYearFilter.value"
        v-model:grade-id="state.gradeFilter.value"
        v-model:status="state.statusFilter.value"
        v-model:overdue-only="state.overdueOnlyFilter.value"
        v-model:opening-balance="state.openingBalanceFilter.value"
        :funds="state.funds.value"
        :academic-years="state.academicYears.value"
        :grades="state.grades.value"
      />
    </FinanceFilterDialog>

    <IssueBillDialog
      v-model:open="dialogs.issueDialogOpen.value"
      :fee-types="state.feeTypes.value"
      :fee-packages="state.feePackages.value"
      :academic-years="state.academicYears.value"
      :semesters="state.semesters.value"
      :students="state.students.value"
      :applicants="state.applicants.value"
      :submitting="state.issueMutation.isPending.value"
      :error-message="dialogs.issueError.value"
      @submit="dialogs.handleIssue"
    />

    <BulkSppDialog
      v-model:open="dialogs.bulkDialogOpen.value"
      :fee-types="state.feeTypes.value"
      :academic-years="state.academicYears.value"
      :semesters="state.semesters.value"
      :grades="state.grades.value"
      :classrooms="state.classrooms.value"
      :students="state.students.value"
      :result="dialogs.bulkResult.value"
      :submitting="state.bulkSppMutation.isPending.value"
      :error-message="dialogs.bulkError.value"
      @submit="dialogs.handleBulkSpp"
      @reset-result="dialogs.bulkResult.value = null"
    />
  </div>
</template>
