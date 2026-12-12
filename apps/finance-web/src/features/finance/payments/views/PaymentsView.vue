<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRouter } from 'vue-router'
import { Download, Plus } from '@lucide/vue'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
} from '@mts241alikhlash/ui/tabs'
import { createPaymentColumns } from '../components/paymentColumns'
import PaymentsDialogs from '../components/PaymentsDialogs.vue'
import PaymentsTable from '../components/PaymentsTable.vue'
import TransferConfirmationsTab from '../components/TransferConfirmationsTab.vue'
import { usePayments } from '../composables/usePayments'
import {
  exportPaymentsToCsv,
  usePaymentsDialogs,
} from '../composables/usePaymentsDialogs'

const router = useRouter()
const state = usePayments()

const cashAccountsById = computed(
  () => new Map(state.cashAccounts.value.map((item) => [item.id, item])),
)
const activeTab = ref<'payments' | 'transfers'>('payments')

const dialogs = usePaymentsDialogs({
  uploadProof: (payload) => state.uploadProofMutation.mutateAsync(payload),
  voidPayment: (args) => state.voidMutation.mutateAsync(args),
})

function openCreate() {
  void router.push({ name: 'finance-payments-new' })
}

const columns = computed(() =>
  createPaymentColumns({
    cashAccountsById: cashAccountsById.value,
    payerDirectory: state.payerDirectory.value,
    canCreate: state.canCreate.value,
    canVoid: state.canVoid.value,
    onPrintReceipt: dialogs.openReceipt,
    onUploadProof: dialogs.openUploadProof,
    onDownloadProof: (payment) => {
      void state.downloadProof(payment)
    },
    onVoid: dialogs.openVoid,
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
        <CardTitle size="lg">Pembayaran Loket</CardTitle>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto p-4"
      >
        <Alert
          v-if="!state.canRead.value"
          class="shrink-0"
          data-testid="payments-no-read-alert"
        >
          <AlertTitle>Akses daftar pembayaran tidak tersedia</AlertTitle>
          <AlertDescription>
            Anda belum memiliki izin membaca daftar pembayaran loket
            (finance-payments.read).
          </AlertDescription>
        </Alert>

        <Tabs
          v-else
          v-model="activeTab"
          class="shrink-0"
        >
          <Card
            gap="none"
            class="overflow-hidden"
          >
            <div
              class="flex flex-row flex-wrap items-stretch justify-between gap-3 border-b bg-muted/30 px-4"
            >
              <TabsList class="-mb-px items-stretch border-b-0">
                <TabsTrigger value="payments">Riwayat Pembayaran</TabsTrigger>
                <TabsTrigger value="transfers">Konfirmasi Transfer</TabsTrigger>
              </TabsList>
              <div
                v-if="activeTab === 'payments'"
                class="my-1.5 flex shrink-0 flex-wrap items-center gap-2 self-center"
              >
                <Button
                  v-if="state.payments.value.length > 0"
                  type="button"
                  variant="outline"
                  data-testid="export-payments-button"
                  @click="
                    exportPaymentsToCsv(
                      state.payments.value,
                      state.payerDirectory.value,
                      cashAccountsById,
                    )
                  "
                >
                  <Download aria-hidden="true" />
                  Unduh Excel
                </Button>
                <Button
                  v-if="state.canCreate.value"
                  type="button"
                  class="shrink-0"
                  data-testid="add-payment-button"
                  @click="openCreate"
                >
                  <Plus aria-hidden="true" />
                  Tambah
                </Button>
              </div>
            </div>

            <CardContent class="p-4">
              <TabsContent value="payments">
                <Alert
                  v-if="state.isError.value"
                  variant="destructive"
                  role="alert"
                  class="shrink-0"
                >
                  <AlertTitle>Gagal memuat daftar pembayaran</AlertTitle>
                  <AlertDescription
                    class="flex items-center justify-between gap-2"
                  >
                    <span>
                      Terjadi gangguan saat mengambil daftar pembayaran loket.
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

                <PaymentsTable
                  v-else
                  v-model:page="state.page.value"
                  v-model:page-size="state.pageSize.value"
                  v-model:sort="state.sort.value"
                  v-model:payer-filter="state.payerFilter.value"
                  v-model:grade-filter="state.gradeFilter.value"
                  v-model:cash-account-filter="state.cashAccountFilter.value"
                  v-model:status-filter="state.statusFilter.value"
                  v-model:date-range="state.dateRange.value"
                  v-model:search="state.search.value"
                  :columns="columns"
                  :payments="state.payments.value"
                  :is-pending="state.isPending.value"
                  :total-items="state.totalItems.value"
                  :cash-accounts="state.cashAccounts.value"
                  :grades="state.grades.value"
                  :students="state.students.value"
                  :applicants="state.applicants.value"
                  :active-filters-count="state.activeFiltersCount.value"
                  @open-filter="dialogs.filterOpen.value = true"
                  @reset-filters="state.resetFilters"
                  @row-click="dialogs.openReceipt"
                />
              </TabsContent>

              <TabsContent value="transfers">
                <TransferConfirmationsTab
                  :can-read="state.canRead.value"
                  :can-create="state.canCreate.value"
                  :cash-accounts="state.cashAccounts.value"
                  @print-receipt="dialogs.openReceiptById"
                />
              </TabsContent>
            </CardContent>
          </Card>
        </Tabs>
      </CardContent>
      <CardFooter plain />
    </Card>

    <PaymentsDialogs
      v-model:filter-open="dialogs.filterOpen.value"
      v-model:receipt-open="dialogs.receiptOpen.value"
      v-model:payer-filter="state.payerFilter.value"
      v-model:grade-filter="state.gradeFilter.value"
      v-model:cash-account-filter="state.cashAccountFilter.value"
      v-model:status-filter="state.statusFilter.value"
      v-model:date-range="state.dateRange.value"
      :cash-accounts="state.cashAccounts.value"
      :grades="state.grades.value"
      :students="state.students.value"
      :applicants="state.applicants.value"
      :receipt-payment-id="dialogs.receiptPaymentId.value"
      :upload-target="dialogs.uploadTarget.value"
      :upload-submitting="state.uploadProofMutation.isPending.value"
      :upload-error="dialogs.uploadError.value"
      :void-target="dialogs.voidTarget.value"
      :void-submitting="state.voidMutation.isPending.value"
      :void-error="dialogs.voidError.value"
      @reset-filters="state.resetFilters"
      @close-upload="dialogs.uploadTarget.value = null"
      @submit-upload="dialogs.handleUploadProof"
      @close-void="dialogs.voidTarget.value = null"
      @submit-void="dialogs.handleVoid"
    />
  </div>
</template>
