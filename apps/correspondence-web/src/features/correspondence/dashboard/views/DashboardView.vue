<script setup lang="ts">
import { computed } from 'vue'
import { useRouter } from 'vue-router'
import { RefreshCw } from '@lucide/vue'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  type AcceptableValue,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import CorrespondencePageCard from '@/shared/components/CorrespondencePageCard.vue'
import DashboardContextCard from '../components/DashboardContextCard.vue'
import DashboardKpiGrid from '../components/DashboardKpiGrid.vue'
import DashboardQuickActionsCard from '../components/DashboardQuickActionsCard.vue'
import { useDashboard } from '../composables/useDashboard'
import type { DashboardQuickAction } from '../types'

interface QuickActionCandidate extends DashboardQuickAction {
  allowed: boolean
}

const router = useRouter()
const dashboard = useDashboard()

function isRouteRegistered(target: string): boolean {
  return router
    .resolve(target)
    .matched.some((record) => record.name !== 'not-found')
}

const quickActions = computed<DashboardQuickAction[]>(() => {
  const candidates: QuickActionCandidate[] = [
    {
      key: 'outgoing-new',
      label: 'Buat Surat Keluar',
      description: 'Susun draf atau terbitkan surat keluar baru.',
      to: '/outgoing/new',
      allowed: dashboard.canCreateLetters.value,
    },
    {
      key: 'outgoing',
      label: 'Surat Keluar',
      description: 'Kelola arsip, draf, dan penomoran surat keluar.',
      to: '/outgoing',
      allowed:
        dashboard.canReadLetters.value && !dashboard.canCreateLetters.value,
    },
    {
      key: 'incoming-create',
      label: 'Catat Surat Masuk',
      description: 'Catat surat masuk baru, unggah scan, dan kelola disposisi.',
      to: '/incoming',
      allowed:
        dashboard.canReadIncoming.value && dashboard.canCreateIncoming.value,
    },
    {
      key: 'incoming',
      label: 'Surat Masuk',
      description: 'Lihat arsip surat masuk dan tindak lanjut disposisi.',
      to: '/incoming',
      allowed:
        dashboard.canReadIncoming.value && !dashboard.canCreateIncoming.value,
    },
    {
      key: 'my-dispositions',
      label: 'Disposisi Saya',
      description: 'Tindak lanjuti disposisi yang ditugaskan kepada Anda.',
      to: '/my-dispositions',
      allowed: dashboard.canReadMyDispositions.value,
    },
    {
      key: 'templates',
      label: 'Kategori & Template',
      description: 'Atur klasifikasi kode surat dan template redaksi.',
      to: '/templates',
      allowed: dashboard.canReadTemplates.value,
    },
    {
      key: 'settings',
      label: 'Pengaturan Kop & Penandatangan',
      description: 'Kelola kop surat, stempel, basmalah, dan penandatangan.',
      to: '/settings',
      allowed: dashboard.canReadSettings.value,
    },
    {
      key: 'profile',
      label: 'Profil Akun',
      description: 'Perbarui informasi profil dan kata sandi akun Anda.',
      to: '/profile',
      allowed: true,
    },
  ]

  return candidates.filter((item) => item.allowed && isRouteRegistered(item.to))
})

function handleYearChange(value: AcceptableValue): void {
  const parsed = Number(value)
  if (Number.isInteger(parsed) && parsed >= 2000) {
    dashboard.setYear(parsed)
  }
}
</script>

<template>
  <CorrespondencePageCard title="Dasbor">
    <template #actions>
      <div class="flex items-center gap-2">
        <span class="text-control text-muted-foreground">Tahun</span>
        <Select
          :model-value="String(dashboard.selectedYear.value)"
          @update:model-value="handleYearChange"
        >
          <SelectTrigger
            aria-label="Pilih tahun"
            data-testid="dashboard-year-select"
            class="w-28"
          >
            <SelectValue placeholder="Tahun" />
          </SelectTrigger>
          <SelectContent>
            <SelectItem
              v-for="year in dashboard.yearOptions.value"
              :key="year"
              :value="String(year)"
            >
              {{ year }}
            </SelectItem>
          </SelectContent>
        </Select>
      </div>
    </template>

    <p class="text-control text-muted-foreground">
      Ringkasan aktivitas persuratan tahun
      <span class="font-medium text-foreground tabular-nums">
        {{ dashboard.selectedYear.value }}
      </span>
    </p>

    <div
      v-if="dashboard.isPending.value"
      class="space-y-4"
      data-testid="dashboard-loading"
    >
      <div class="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
        <Skeleton
          v-for="n in 4"
          :key="n"
          class="h-24 w-full rounded-lg"
        />
      </div>
      <div class="grid gap-4 lg:grid-cols-2">
        <Skeleton class="h-36 w-full rounded-lg" />
        <Skeleton class="h-36 w-full rounded-lg" />
      </div>
    </div>

    <Alert
      v-else-if="dashboard.isError.value"
      variant="destructive"
      role="alert"
    >
      <AlertTitle>Gagal memuat ringkasan persuratan</AlertTitle>
      <AlertDescription
        class="flex flex-wrap items-center justify-between gap-2"
      >
        <span>
          Terjadi gangguan saat mengambil rekap surat dan konteks madrasah.
        </span>
        <Button
          type="button"
          variant="outline"
          data-testid="dashboard-retry"
          @click="() => void dashboard.refetch()"
        >
          <RefreshCw aria-hidden="true" />
          Muat Ulang
        </Button>
      </AlertDescription>
    </Alert>

    <template v-else-if="dashboard.summary.value">
      <DashboardKpiGrid :summary="dashboard.summary.value" />

      <div class="grid gap-4 lg:grid-cols-2">
        <DashboardContextCard
          :context="dashboard.context.value"
          :logo-url="dashboard.logoUrl.value"
        />

        <DashboardQuickActionsCard :actions="quickActions" />
      </div>
    </template>
  </CorrespondencePageCard>
</template>
