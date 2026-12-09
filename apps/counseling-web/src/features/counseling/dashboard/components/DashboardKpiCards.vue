<script setup lang="ts">
import { computed } from 'vue'
import { Card, CardContent } from '@mts241alikhlash/ui/card'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { LETTER_TYPE_LABELS } from '@/shared/labels'
import type { CounselingDashboardSummary } from '../types'

const props = defineProps<{
  summary: CounselingDashboardSummary | null
  isPending: boolean
}>()

const letterBreakdown = computed(() => {
  const list = props.summary?.issuedLettersByType ?? []
  if (list.length === 0) return 'Belum ada surat terbit'
  return list
    .map((item) => `${LETTER_TYPE_LABELS[item.letterType]}: ${item.count}`)
    .join(' · ')
})
</script>

<template>
  <div
    v-if="isPending"
    class="grid gap-4 sm:grid-cols-2 lg:grid-cols-5"
  >
    <Skeleton
      v-for="idx in 5"
      :key="idx"
      class="h-24 w-full rounded-lg"
    />
  </div>

  <div
    v-else-if="summary"
    class="grid gap-4 sm:grid-cols-2 lg:grid-cols-5"
  >
    <Card class="shadow-none">
      <CardContent variant="standard">
        <p class="text-xs font-medium text-muted-foreground">
          Pelanggaran Terbuka
        </p>
        <p
          class="mt-1 text-2xl font-semibold tabular-nums"
          :class="summary.openIncidentsCount > 0 ? 'text-warning' : ''"
        >
          {{ summary.openIncidentsCount }}
        </p>
        <p class="mt-0.5 text-xs text-muted-foreground">
          Menunggu tindak lanjut
        </p>
      </CardContent>
    </Card>

    <Card class="shadow-none">
      <CardContent variant="standard">
        <p class="text-xs font-medium text-muted-foreground">
          Kesiangan Bulan Ini
        </p>
        <p class="mt-1 text-2xl font-semibold tabular-nums">
          {{ summary.monthlyTardinessCount }}
        </p>
        <p class="mt-0.5 text-xs text-muted-foreground">
          Catatan keterlambatan
        </p>
      </CardContent>
    </Card>

    <Card class="shadow-none">
      <CardContent variant="standard">
        <p class="text-xs font-medium text-muted-foreground">Kasus Aktif</p>
        <p
          class="mt-1 text-2xl font-semibold tabular-nums"
          :class="summary.activeCasesCount > 0 ? 'text-info' : ''"
        >
          {{ summary.activeCasesCount }}
        </p>
        <p class="mt-0.5 text-xs text-muted-foreground">
          Dalam pendampingan BK
        </p>
      </CardContent>
    </Card>

    <Card class="shadow-none">
      <CardContent variant="standard">
        <p class="text-xs font-medium text-muted-foreground">
          Surat Terbit Semester Ini
        </p>
        <p class="mt-1 text-2xl font-semibold tabular-nums">
          {{ summary.issuedLettersCount }}
        </p>
        <p class="mt-0.5 truncate text-xs text-muted-foreground">
          {{ letterBreakdown }}
        </p>
      </CardContent>
    </Card>

    <Card class="shadow-none">
      <CardContent variant="standard">
        <p class="text-xs font-medium text-muted-foreground">
          Santri Sedang Izin Keluar
        </p>
        <p
          class="mt-1 text-2xl font-semibold tabular-nums"
          :class="
            summary.studentsCurrentlyOutCount > 0
              ? 'text-destructive'
              : 'text-success'
          "
        >
          {{ summary.studentsCurrentlyOutCount }}
        </p>
        <p class="mt-0.5 text-xs text-muted-foreground">
          Belum kembali ke madrasah
        </p>
      </CardContent>
    </Card>
  </div>
</template>
