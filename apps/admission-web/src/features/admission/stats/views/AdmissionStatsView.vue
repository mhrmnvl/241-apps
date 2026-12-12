<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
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
import { extractAdmissionError } from '@/shared/error'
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
    ? extractAdmissionError(
        statsQuery.error.value,
        'Gagal memuat statistik PSB.',
      )
    : null,
)
</script>

<template>
  <div class="space-y-4 p-4 sm:p-6">
    <div class="flex flex-wrap items-end justify-between gap-3">
      <div>
        <h1 class="text-xl font-semibold">Penerimaan Santri Baru</h1>
        <p class="text-sm text-muted-foreground">
          Ringkasan pendaftar dan kapasitas gelombang aktif.
        </p>
      </div>
      <div class="flex flex-wrap gap-3">
        <FloatingLabelField
          v-if="yearOptions.length > 0"
          label="Tahun Ajaran"
          :for="yearId"
          class="w-44"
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
          class="w-48"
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
    </div>

    <div
      v-if="loadError"
      role="alert"
      class="space-y-3 rounded-md border border-destructive/30 bg-destructive/5 p-4"
    >
      <p class="text-control text-destructive">{{ loadError }}</p>
      <Button
        variant="outline"
        size="sm"
        @click="statsQuery.refetch()"
      >
        Coba lagi
      </Button>
    </div>

    <div
      v-else-if="statsQuery.isLoading.value && !stats"
      class="grid gap-4 sm:grid-cols-2 lg:grid-cols-4"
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

      <div class="grid gap-4 lg:grid-cols-2">
        <StatsStatusBreakdown :by-status="stats.byStatus" />
        <StatsWaveCapacity :waves="stats.waves" />
      </div>
    </template>
  </div>
</template>
