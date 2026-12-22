<script setup lang="ts">
import { formatMonthYear } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { BackButton } from '@mts241alikhlash/ui'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import PayslipCard from '../components/PayslipCard.vue'
import { usePayslipDetail } from '../composables/usePayslips'

const route = useRoute()
const router = useRouter()
const payslipId = computed(() => String(route.params.id ?? ''))
const detailQuery = usePayslipDetail(payslipId)
const payslip = computed(() => detailQuery.data.value ?? null)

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
  <div class="space-y-4 p-4 sm:p-6">
    <PayslipCard
      v-if="payslip"
      :payslip="payslip"
    >
      <template #leading>
        <BackButton
          label="Kembali ke penggajian"
          @click="void router.push(`/payroll/runs/${payslip.run.id}`)"
        />
      </template>
    </PayslipCard>
    <div
      v-else-if="detailQuery.isPending.value"
      class="py-12 text-center text-sm text-muted-foreground"
    >
      Memuat…
    </div>
  </div>
</template>
