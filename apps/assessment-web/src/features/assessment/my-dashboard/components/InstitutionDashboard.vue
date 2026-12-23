<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed } from 'vue'
import { RouterLink } from 'vue-router'
import { useQuery } from '@tanstack/vue-query'
import { AlertCircle } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { rdmApi, rdmKeys } from '@/features/assessment/rdm'
import { useInstitutionDashboardQuery } from '../composables/useInstitutionDashboardQuery'
import {
  buildInstitutionKpis,
  summarizeRdmStatus,
} from '../logic/institutionDashboardKpis'
import InstitutionCompletenessCard from './InstitutionCompletenessCard.vue'
import InstitutionSummaryCard from './InstitutionSummaryCard.vue'

const { can } = useRoleGuard()
const canOpenTeaching = computed(() => can('teaching-assignments.read'))
const canOpenRapor = computed(() => can('homeroom-records.read'))
const canPushRdm = computed(() => can('assessment-items.rdm-push-all'))

const query = useInstitutionDashboardQuery()
const semesterId = computed(() => query.data.value?.semester?.id ?? '')

const rdmQuery = useQuery({
  queryKey: computed(() => rdmKeys.pushStatus(semesterId.value)),
  queryFn: () => rdmApi.pushStatus(semesterId.value),
  enabled: computed(() => canPushRdm.value && Boolean(semesterId.value)),
})

const completeness = computed(() => query.data.value?.scoreCompleteness ?? [])
const loadError = computed(() =>
  query.error.value
    ? readServiceError(query.error.value, 'Gagal memuat data dasbor.')
    : null,
)
const rdmStats = computed(() => summarizeRdmStatus(rdmQuery.data.value))
const rdmLoading = computed(
  () =>
    query.isPending.value ||
    (canPushRdm.value && Boolean(semesterId.value) && rdmQuery.isPending.value),
)

const kpis = computed(() =>
  buildInstitutionKpis({
    data: query.data.value ?? null,
    rdmStats: rdmStats.value,
    loading: query.isPending.value,
    rdmLoading: rdmLoading.value,
    canOpenTeaching: canOpenTeaching.value,
    canOpenRapor: canOpenRapor.value,
    canPushRdm: canPushRdm.value,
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
        <CardTitle size="lg">Dasbor</CardTitle>
      </CardHeader>

      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <Alert
          v-if="loadError"
          variant="destructive"
        >
          <AlertCircle class="size-4" />
          <AlertDescription>{{ loadError }}</AlertDescription>
        </Alert>

        <template v-else>
          <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
            <component
              :is="kpi.routeName ? RouterLink : 'div'"
              v-for="kpi in kpis"
              :key="kpi.key"
              v-bind="kpi.routeName ? { to: { name: kpi.routeName } } : {}"
              class="block"
            >
              <Card
                gap="none"
                class="h-full transition-colors"
                :class="kpi.routeName && 'hover:border-primary/40'"
              >
                <CardContent variant="standard">
                  <div
                    v-if="kpi.loading"
                    class="space-y-1.5"
                  >
                    <Skeleton class="h-3.5 w-20" />
                    <Skeleton class="h-6 w-16" />
                  </div>
                  <div
                    v-else
                    class="flex items-center justify-between gap-2"
                  >
                    <div class="min-w-0">
                      <p class="text-[var(--text-label)] text-muted-foreground">
                        {{ kpi.label }}
                      </p>
                      <p
                        class="mt-0.5 truncate text-base font-semibold tabular-nums"
                      >
                        {{ kpi.value }}
                      </p>
                    </div>
                    <div
                      class="flex size-8 shrink-0 items-center justify-center rounded-lg"
                      :class="kpi.iconClass"
                    >
                      <component
                        :is="kpi.icon"
                        class="size-4"
                      />
                    </div>
                  </div>
                </CardContent>
              </Card>
            </component>
          </div>

          <div class="grid gap-4 lg:grid-cols-3 lg:items-stretch">
            <InstitutionCompletenessCard
              class="lg:col-span-2"
              :rows="completeness"
              :loading="query.isPending.value"
            />
            <InstitutionSummaryCard
              class="lg:col-span-1"
              :published="query.data.value?.examScores.published ?? null"
              :unpublished="query.data.value?.examScores.unpublished ?? null"
              :rdm-stats="rdmStats"
              :loading="rdmLoading"
            />
          </div>
        </template>
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
