<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { ref } from 'vue'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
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
import type {
  PayrollRunIntegrationItem,
  PostAdmissionPaymentsPayload,
  PostPayrollRunPayload,
} from '../../shared/types'
import AdmissionQueueTab from '../components/AdmissionQueueTab.vue'
import PayrollPostDialog from '../components/PayrollPostDialog.vue'
import PayrollQueueTab from '../components/PayrollQueueTab.vue'
import { useIntegrations } from '../composables/useIntegrations'

const {
  canPost,
  canAccess,
  payrollYearFilter,
  admissionPayments,
  admissionQueueTruncated,
  admissionPending,
  admissionError,
  refetchAdmissions,
  payrollRuns,
  payrollPending,
  payrollError,
  refetchPayrolls,
  cashAccounts,
  accounts,
  funds,
  postAdmissionMutation,
  postPayrollMutation,
} = useIntegrations()

const activeTab = ref<'admission' | 'payroll'>('admission')
const admissionTabRef = ref<InstanceType<typeof AdmissionQueueTab> | null>(null)
const selectedPayrollRun = ref<PayrollRunIntegrationItem | null>(null)
const payrollDialogError = ref<string | null>(null)

async function handlePostAdmission(payload: PostAdmissionPaymentsPayload) {
  try {
    await postAdmissionMutation.mutateAsync(payload)
    admissionTabRef.value?.clearSelection()
  } catch {
    return
  }
}

function openPayrollDialog(run: PayrollRunIntegrationItem) {
  payrollDialogError.value = null
  selectedPayrollRun.value = run
}

async function handlePostPayroll(payload: PostPayrollRunPayload) {
  payrollDialogError.value = null
  try {
    await postPayrollMutation.mutateAsync(payload)
    selectedPayrollRun.value = null
  } catch (error: unknown) {
    payrollDialogError.value = readServiceError(
      error,
      'Gagal memposting daftar gaji ke jurnal.',
    )
  }
}
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Tarik PPDB &amp; Gaji</CardTitle>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <Alert
          v-if="!canAccess"
          class="shrink-0"
          data-testid="integrations-no-access-alert"
        >
          <AlertTitle>Akses Tarik PPDB &amp; Gaji tidak tersedia</AlertTitle>
          <AlertDescription>
            Anda belum memiliki izin mengelola integrasi PPDB dan daftar gaji
            (finance-integrations.post).
          </AlertDescription>
        </Alert>

        <Tabs
          v-else
          v-model="activeTab"
          class="shrink-0 space-y-4"
        >
          <TabsList class="min-w-0 max-w-full">
            <TabsTrigger value="admission">Antrean PPDB</TabsTrigger>
            <TabsTrigger value="payroll">Antrean Gaji</TabsTrigger>
          </TabsList>

          <TabsContent value="admission">
            <AdmissionQueueTab
              ref="admissionTabRef"
              :payments="admissionPayments"
              :cash-accounts="cashAccounts"
              :is-truncated="admissionQueueTruncated"
              :is-pending="admissionPending"
              :is-error="admissionError"
              :can-post="canPost"
              :posting="postAdmissionMutation.isPending.value"
              @refresh="() => void refetchAdmissions()"
              @post="handlePostAdmission"
            />
          </TabsContent>

          <TabsContent value="payroll">
            <PayrollQueueTab
              v-model:year-filter="payrollYearFilter"
              :runs="payrollRuns"
              :is-pending="payrollPending"
              :is-error="payrollError"
              :can-post="canPost"
              @refresh="() => void refetchPayrolls()"
              @open-post="openPayrollDialog"
            />
          </TabsContent>
        </Tabs>
      </CardContent>
      <CardFooter plain />
    </Card>

    <PayrollPostDialog
      :open="selectedPayrollRun !== null"
      :run="selectedPayrollRun"
      :cash-accounts="cashAccounts"
      :accounts="accounts"
      :funds="funds"
      :submitting="postPayrollMutation.isPending.value"
      :error-message="payrollDialogError"
      @update:open="(val) => val || (selectedPayrollRun = null)"
      @submit="handlePostPayroll"
    />
  </div>
</template>
