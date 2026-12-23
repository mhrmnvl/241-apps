<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { AlertCircle } from '@lucide/vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import {
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { computed, useId, watch } from 'vue'
import StatsStatusBreakdown from '../components/StatsStatusBreakdown.vue'
import StatsSummaryCards from '../components/StatsSummaryCards.vue'
import StatsWaveCapacity from '../components/StatsWaveCapacity.vue'
import { useAdmissionStats } from '../composables/useAdmissionStats'

const yearFilter = useQueryState('year', queryString('ALL'))
const waveFilter = useQueryState('wave', queryString('ALL'))
const yearId = useId()
const waveId = useId()

const { statsQuery, waves, waveOptions, academicYears, filterParams } =
  useAdmissionStats(yearFilter, waveFilter)

const yearOptions = computed(() =>
  [...academicYears.value].sort((a, b) => b.name.localeCompare(a.name)),
)

watch(yearFilter, () => {
  if (
    waveFilter.value !== 'ALL' &&
    !waveOptions.value.some((wave) => wave.id === waveFilter.value)
  ) {
    waveFilter.value = 'ALL'
  }
})

const scopeLabel = computed(() => {
  const wave = waves.value.find((item) => item.id === filterParams.value.waveId)
  if (wave) return wave.name
  const year = academicYears.value.find((item) => item.id === yearFilter.value)
  return year ? `Tahun Ajaran ${year.name}` : 'Semua tahun ajaran'
})

const stats = computed(() => statsQuery.data.value ?? null)
const needsAction = computed(() => {
  const byStatus = stats.value?.byStatus ?? {}
  return (
    (byStatus.SUBMITTED ?? 0) +
    (byStatus.VERIFIED ?? 0) +
    (byStatus.ACCEPTED ?? 0)
  )
})

const loadError = computed(() =>
  statsQuery.isError.value
    ? readServiceError(
        statsQuery.error.value,
        'Gagal memuat statistik PSB.',
      )
    : null,
)
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Penerimaan Santri Baru</CardTitle>
      </CardHeader>
      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <div class="flex shrink-0 flex-wrap items-end gap-3">
          <FloatingLabelField
            v-if="yearOptions.length > 0"
            label="Tahun Ajaran"
            :for="yearId"
            class="w-fit min-w-36"
            floating
          >
            <Select v-model="yearFilter">
              <SelectTrigger
                :id="yearId"
                class="w-full"
              >
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value="ALL">Semua</SelectItem>
                <SelectItem
                  v-for="year in yearOptions"
                  :key="year.id"
                  :value="year.id"
                >
                  {{ year.name }}
                </SelectItem>
              </SelectContent>
            </Select>
          </FloatingLabelField>

          <FloatingLabelField
            label="Gelombang"
            :for="waveId"
            class="w-fit min-w-44 max-w-64"
            floating
          >
            <Select v-model="waveFilter">
              <SelectTrigger
                :id="waveId"
                class="w-full"
              >
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value="ALL">Semua</SelectItem>
                <SelectItem
                  v-for="wave in waveOptions"
                  :key="wave.id"
                  :value="wave.id"
                >
                  {{ wave.name }}
                </SelectItem>
              </SelectContent>
            </Select>
          </FloatingLabelField>
        </div>

        <Alert
          v-if="loadError"
          variant="destructive"
          class="shrink-0"
        >
          <AlertCircle class="size-4" />
          <AlertDescription class="flex items-center justify-between gap-3">
            <span>{{ loadError }}</span>
            <Button
              variant="outline"
              size="sm"
              @click="statsQuery.refetch()"
            >
              Coba lagi
            </Button>
          </AlertDescription>
        </Alert>

        <div
          v-else-if="statsQuery.isLoading.value && !stats"
          class="grid shrink-0 gap-4 sm:grid-cols-2 lg:grid-cols-4"
        >
          <Skeleton
            v-for="n in 4"
            :key="n"
            class="h-28 w-full"
          />
        </div>

        <template v-else-if="stats">
          <StatsSummaryCards
            :total="stats.total"
            :needs-action="needsAction"
            :accepted="stats.byStatus.ACCEPTED ?? 0"
            :enrolled="stats.byStatus.ENROLLED ?? 0"
            :scope-label="scopeLabel"
          />

          <div class="grid shrink-0 gap-4 lg:grid-cols-2">
            <StatsStatusBreakdown :by-status="stats.byStatus" />
            <StatsWaveCapacity :waves="stats.waves" />
          </div>
        </template>
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
