<script setup lang="ts">
import { currentYearWib } from '@mts241alikhlash/web-shared/utils/format'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { MONTH_NAMES } from '@mts241alikhlash/web-shared/constants/labels'
import { computed, ref } from 'vue'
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
import type { PostOpeningBalancePayload } from '../../shared/types'
import OpeningBalanceForm from '../components/OpeningBalanceForm.vue'
import PeriodActionDialogs from '../components/PeriodActionDialogs.vue'
import type { PeriodMonthRow } from '../components/periodColumns'
import PeriodsTab from '../components/PeriodsTab.vue'
import ReopenPeriodDialog from '../components/ReopenPeriodDialog.vue'
import { usePeriodsSettings } from '../composables/usePeriodsSettings'

const currentYear = currentYearWib()
const YEAR_OPTIONS = Array.from(
  { length: 4 },
  (_, index) => currentYear - 2 + index,
)

const {
  selectedYear,
  canReadPeriods,
  canClosePeriod,
  canReopenPeriod,
  canManageOpeningBalance,
  periods,
  periodsPending,
  periodsError,
  refetchPeriods,
  accounts,
  cashAccounts,
  funds,
  closePeriodMutation,
  reopenPeriodMutation,
  postOpeningBalanceMutation,
} = usePeriodsSettings()

const activeTab = ref(canReadPeriods.value ? 'periods' : 'opening-balance')

const monthRows = computed<PeriodMonthRow[]>(() => {
  const byMonth = new Map(periods.value.map((item) => [item.month, item]))
  return MONTH_NAMES.map((monthLabel, index) => {
    const month = index + 1
    const existing = byMonth.get(month)
    return {
      year: selectedYear.value,
      month,
      monthLabel,
      status: existing?.status ?? 'OPEN',
      closedAt: existing?.closedAt ?? null,
      reopenReason: existing?.reopenReason ?? null,
    }
  })
})

const closeTarget = ref<PeriodMonthRow | null>(null)
const reopenTarget = ref<{ year: number; month: number } | null>(null)
const reopenError = ref<string | null>(null)
const openingError = ref<string | null>(null)
const pendingOpeningPayload = ref<PostOpeningBalancePayload | null>(null)
const openingFormRef = ref<InstanceType<typeof OpeningBalanceForm> | null>(null)

async function confirmClose() {
  if (!closeTarget.value) return
  try {
    await closePeriodMutation.mutateAsync({
      year: closeTarget.value.year,
      month: closeTarget.value.month,
    })
  } finally {
    closeTarget.value = null
  }
}

async function handleReopen(payload: {
  year: number
  month: number
  reopenReason: string
}) {
  reopenError.value = null
  try {
    await reopenPeriodMutation.mutateAsync(payload)
    reopenTarget.value = null
  } catch (error: unknown) {
    reopenError.value = readServiceError(
      error,
      'Gagal membuka kembali periode.',
    )
  }
}

function handleOpeningBalance(payload: PostOpeningBalancePayload) {
  openingError.value = null
  pendingOpeningPayload.value = payload
}

async function confirmOpeningBalance() {
  if (!pendingOpeningPayload.value) return
  openingError.value = null
  try {
    await postOpeningBalanceMutation.mutateAsync(pendingOpeningPayload.value)
    openingFormRef.value?.resetEntry()
    pendingOpeningPayload.value = null
  } catch (error: unknown) {
    pendingOpeningPayload.value = null
    openingError.value = readServiceError(error, 'Gagal memposting saldo awal.')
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
        <CardTitle size="lg">Periode &amp; Saldo Awal</CardTitle>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto p-4"
      >
        <Tabs
          v-model="activeTab"
          class="shrink-0"
        >
          <Card
            gap="none"
            class="overflow-hidden"
          >
            <div
              class="flex flex-row items-stretch justify-between gap-3 border-b bg-muted/30 px-4"
            >
              <TabsList class="-mb-px items-stretch border-b-0">
                <TabsTrigger
                  v-if="canReadPeriods"
                  value="periods"
                >
                  Periode Fiskal
                </TabsTrigger>
                <TabsTrigger
                  v-if="canManageOpeningBalance"
                  value="opening-balance"
                >
                  Saldo Awal
                </TabsTrigger>
              </TabsList>
            </div>

            <CardContent class="p-4">
              <TabsContent
                v-if="canReadPeriods"
                value="periods"
              >
                <PeriodsTab
                  v-model:selected-year="selectedYear"
                  :year-options="YEAR_OPTIONS"
                  :month-rows="monthRows"
                  :is-loading="periodsPending"
                  :is-error="periodsError"
                  :can-close="canClosePeriod"
                  :can-reopen="canReopenPeriod"
                  @close="(row) => (closeTarget = row)"
                  @reopen="
                    (row) => {
                      reopenError = null
                      reopenTarget = { year: row.year, month: row.month }
                    }
                  "
                  @retry="() => void refetchPeriods()"
                />
              </TabsContent>

              <TabsContent
                v-if="canManageOpeningBalance"
                value="opening-balance"
              >
                <OpeningBalanceForm
                  ref="openingFormRef"
                  :accounts="accounts"
                  :cash-accounts="cashAccounts"
                  :funds="funds"
                  :submitting="postOpeningBalanceMutation.isPending.value"
                  :error-message="openingError"
                  @submit="handleOpeningBalance"
                />
              </TabsContent>
            </CardContent>
          </Card>
        </Tabs>
      </CardContent>
      <CardFooter plain />
    </Card>

    <PeriodActionDialogs
      :close-target="closeTarget"
      :closing="closePeriodMutation.isPending.value"
      :pending-opening-payload="pendingOpeningPayload"
      :posting-opening="postOpeningBalanceMutation.isPending.value"
      @cancel-close="closeTarget = null"
      @confirm-close="confirmClose"
      @cancel-opening="pendingOpeningPayload = null"
      @confirm-opening="confirmOpeningBalance"
    />

    <ReopenPeriodDialog
      :open="reopenTarget !== null"
      :period="reopenTarget"
      :submitting="reopenPeriodMutation.isPending.value"
      :error-message="reopenError"
      @update:open="(val) => val || (reopenTarget = null)"
      @submit="handleReopen"
    />
  </div>
</template>
