<script setup lang="ts">
import { computed } from 'vue'
import { RouterLink } from 'vue-router'
import { ChevronRight } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import type { InstitutionRdmStats } from '../logic/institutionDashboardKpis'

defineProps<{
  published: number | null
  unpublished: number | null
  rdmStats: InstitutionRdmStats | null
  loading?: boolean
}>()

const { can } = useRoleGuard()
const canPushRdm = computed(() => can('assessment-items.rdm-push-all'))
const canOpenReportCard = computed(() => can('homeroom-records.read'))

const actionRoute = computed(() =>
  canPushRdm.value
    ? { name: 'rdm-push-all', label: 'Kirim ke RDM' }
    : canOpenReportCard.value
      ? { name: 'homeroom-report-card', label: 'Rapor Siswa' }
      : null,
)
</script>

<template>
  <Card
    gap="none"
    class="h-full"
  >
    <CardHeader standard>
      <CardTitle size="md">Rapor &amp; RDM</CardTitle>
      <Button
        v-if="actionRoute"
        as-child
        variant="ghost"
        size="sm"
      >
        <RouterLink :to="{ name: actionRoute.name }">
          {{ actionRoute.label }}
          <ChevronRight />
        </RouterLink>
      </Button>
    </CardHeader>

    <CardContent variant="standard">
      <div
        v-if="loading"
        class="grid grid-cols-2 gap-4"
      >
        <Skeleton
          v-for="i in 6"
          :key="i"
          class="h-10 w-full rounded-md"
        />
      </div>

      <dl
        v-else
        class="grid grid-cols-2 gap-4"
      >
        <div>
          <dt class="text-[var(--text-label)] text-muted-foreground">
            Rapor Terbit
          </dt>
          <dd class="mt-0.5 font-medium text-success tabular-nums">
            {{ published === null ? '-' : `${published} siswa` }}
          </dd>
        </div>
        <div>
          <dt class="text-[var(--text-label)] text-muted-foreground">
            Rapor Draf
          </dt>
          <dd class="mt-0.5 tabular-nums text-muted-foreground">
            {{ unpublished === null ? '-' : `${unpublished} siswa` }}
          </dd>
        </div>
        <div>
          <dt class="text-[var(--text-label)] text-muted-foreground">
            RDM Berhasil
          </dt>
          <dd class="mt-0.5 font-medium text-success tabular-nums">
            {{ rdmStats ? `${rdmStats.success} mapel` : '-' }}
          </dd>
        </div>
        <div>
          <dt class="text-[var(--text-label)] text-muted-foreground">
            RDM Siap Kirim
          </dt>
          <dd class="mt-0.5 font-medium text-info tabular-nums">
            {{ rdmStats ? `${rdmStats.ready} mapel` : '-' }}
          </dd>
        </div>
        <div>
          <dt class="text-[var(--text-label)] text-muted-foreground">
            RDM Gagal
          </dt>
          <dd
            class="mt-0.5 tabular-nums"
            :class="rdmStats?.failed ? 'font-medium text-destructive' : ''"
          >
            {{ rdmStats ? `${rdmStats.failed} mapel` : '-' }}
          </dd>
        </div>
        <div>
          <dt class="text-[var(--text-label)] text-muted-foreground">
            RDM Belum Siap
          </dt>
          <dd class="mt-0.5 tabular-nums text-muted-foreground">
            {{ rdmStats ? `${rdmStats.notReady} mapel` : '-' }}
          </dd>
        </div>
      </dl>
    </CardContent>
  </Card>
</template>
