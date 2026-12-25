<script setup lang="ts">
import { PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { formatMonthYear } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import PayslipCard from '../components/PayslipCard.vue'
import { usePayslipDetail } from '../composables/usePayslips'

const route = useRoute()
const router = useRouter()
const payslipId = computed(() => String(route.params.id ?? ''))
const detailQuery = usePayslipDetail(payslipId)
const payslip = computed(() => detailQuery.data.value ?? null)
const loadError = computed(() =>
  detailQuery.error.value
    ? readServiceError(detailQuery.error.value, 'Gagal memuat slip gaji.')
    : null,
)

function goBack() {
  void router.push(
    payslip.value ? `/salary/runs/${payslip.value.run.id}` : '/salary/runs',
  )
}

useBreadcrumbs(() => {
  const name = payslip.value
    ? `${payslip.value.employee.displayName ?? payslip.value.employee.username} · ${formatMonthYear(payslip.value.run.year, payslip.value.run.month)}`
    : null
  if (!name) return null
  const trail = route.meta.breadcrumbs ?? []
  return [...trail.slice(0, -1), { title: name }]
})
</script>

<template>
  <PageCard
    title="Detail Slip Gaji"
    back-label="Kembali ke penggajian"
    @back="goBack"
  >
    <ServiceUnavailable
      v-if="loadError"
      subject="Slip gaji"
      :message="loadError"
      :retry="() => void detailQuery.refetch()"
      :is-retrying="detailQuery.isFetching.value"
    />
    <PayslipCard
      v-else-if="payslip"
      :payslip="payslip"
    />
    <p
      v-else
      class="py-12 text-center text-sm text-muted-foreground"
    >
      Memuat…
    </p>
  </PageCard>
</template>
