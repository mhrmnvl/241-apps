<script setup lang="ts">
import { computed } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { Loader2 } from '@lucide/vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { studentScoreApi } from '@/features/assessment/student-score'
import { raporApi } from '../api/raporApi'
import { raporKeys } from '../queryKeys'
import type { RaporScoreRow, ReportCardDto } from '../types'
import RaporDetailSubjectsTable from './RaporDetailSubjectsTable.vue'

const props = withDefaults(
  defineProps<{
    open: boolean
    rapor: ReportCardDto | null
    scope?: 'own' | 'any'
  }>(),
  { scope: 'any' },
)

const emit = defineEmits<{ 'update:open': [value: boolean] }>()

const activeId = computed(() => (props.open ? (props.rapor?.id ?? '') : ''))
const activeEnrollmentId = computed(() =>
  props.open ? (props.rapor?.enrollmentId ?? '') : '',
)

const detailQuery = useQuery({
  queryKey: computed(() => raporKeys.detail(activeId.value, props.scope)),
  queryFn: () =>
    props.scope === 'own'
      ? raporApi.getMyRaporDetail(activeId.value)
      : raporApi.getRaporDetail(activeId.value),
  enabled: computed(() => activeId.value.length > 0),
})

const scoresQuery = useQuery({
  queryKey: computed(() =>
    raporKeys.scores(activeEnrollmentId.value, props.scope),
  ),
  queryFn: async (): Promise<RaporScoreRow[]> => {
    const params = { enrollmentId: activeEnrollmentId.value }
    const raw =
      props.scope === 'own'
        ? await studentScoreApi.listMyScores(params)
        : await studentScoreApi.listScores(params)
    return raw.map((item) => ({
      subject: item.assessmentItem?.name ?? '-',
      type: item.assessmentItem?.type ?? '-',
      score: item.score ?? null,
      weight: item.assessmentItem?.weight ?? 1,
    }))
  },
  enabled: computed(() => activeEnrollmentId.value.length > 0),
})

const loadingDetail = computed(
  () =>
    activeId.value.length > 0 &&
    (detailQuery.isPending.value || scoresQuery.isPending.value),
)
const detailData = computed(() => detailQuery.data.value ?? null)
const scores = computed(() => scoresQuery.data.value ?? [])
</script>

<template>
  <Dialog
    :open="open"
    @update:open="(val) => emit('update:open', val)"
  >
    <DialogContent size="xl">
      <DialogHeader standard>
        <DialogTitle>
          {{
            rapor?.enrollment?.student?.user?.profile?.name || 'Detail Rapor'
          }}
        </DialogTitle>
        <DialogDescription>
          Detail rapor {{ rapor?.enrollment?.classroom?.code ?? '' }}.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-4">
        <div
          v-if="loadingDetail"
          class="flex items-center justify-center py-6"
        >
          <Loader2 class="size-5 animate-spin text-muted-foreground" />
        </div>

        <template v-else-if="detailData">
          <dl
            class="flex flex-wrap items-start justify-between gap-x-6 gap-y-2 rounded-md border bg-muted/30 px-4 py-2"
          >
            <div class="flex flex-col gap-0.5">
              <dt class="text-control text-muted-foreground">Rata-rata</dt>
              <dd class="font-medium">
                {{
                  detailData.totalAverage !== null &&
                  detailData.totalAverage !== undefined
                    ? Number(detailData.totalAverage).toFixed(2)
                    : '-'
                }}
              </dd>
            </div>
            <div class="flex flex-col gap-0.5">
              <dt class="text-control text-muted-foreground">Peringkat</dt>
              <dd class="font-medium">{{ detailData.rank ?? '-' }}</dd>
            </div>
            <div class="flex flex-col gap-0.5">
              <dt class="text-control text-muted-foreground">Status</dt>
              <dd class="font-medium">
                <Badge
                  :variant="detailData.isPublished ? 'success' : 'warning'"
                >
                  {{ detailData.isPublished ? 'Diterbitkan' : 'Draf' }}
                </Badge>
              </dd>
            </div>
          </dl>

          <div class="space-y-2">
            <h4 class="text-control font-semibold">Kehadiran</h4>
            <dl
              class="flex flex-wrap items-start justify-between gap-x-6 gap-y-2 rounded-md border bg-muted/30 px-4 py-2"
            >
              <div class="flex flex-col gap-0.5">
                <dt class="text-control text-muted-foreground">Alpha</dt>
                <dd class="font-medium text-destructive">
                  {{ detailData.attendance.ABSENT }}
                </dd>
              </div>
              <div class="flex flex-col gap-0.5">
                <dt class="text-control text-muted-foreground">Sakit</dt>
                <dd class="font-medium text-warning">
                  {{ detailData.attendance.SICK }}
                </dd>
              </div>
              <div class="flex flex-col gap-0.5">
                <dt class="text-control text-muted-foreground">Izin</dt>
                <dd class="font-medium text-info">
                  {{ detailData.attendance.EXCUSED }}
                </dd>
              </div>
            </dl>
          </div>

          <RaporDetailSubjectsTable
            :subjects="detailData.subjects"
            :scores="scores"
          />
        </template>
      </DialogBody>

      <DialogFooter standard>
        <Button
          variant="outline"
          @click="emit('update:open', false)"
        >
          Tutup
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
