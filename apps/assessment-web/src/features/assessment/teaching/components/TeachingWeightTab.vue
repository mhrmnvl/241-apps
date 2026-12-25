<script setup lang="ts">
import { ASSESSMENT_TYPE_LABELS } from '@/features/assessment/assessment-item/constants/category'
import { computed, ref } from 'vue'
import { useQuery, useQueryClient } from '@tanstack/vue-query'
import { SlidersHorizontal } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { TableCell, TableRow } from '@mts241alikhlash/ui/table'
import {
  assessmentWeightApi,
  toPartWeights,
} from '@/features/assessment/assessment-weight'
import {
  DEFAULT_PART_WEIGHTS,
  SUMATIF_TYPES,
  toSumatifShares,
} from '@/features/assessment/assessment-weight/types'
import AssessmentWeightDialog from '@/features/assessment/assessment-weight/components/AssessmentWeightDialog.vue'
import type { TeachingAssignment } from '@/features/lookup/teaching-assignment'
import { classroomLabel } from '../logic/groupTeachingAssignments'
import { teachingQueryKeys } from '../queryKeys'
import {
  createTeachingWeightColumns,
  type WeightRow,
} from './teachingWeightColumns'

const props = defineProps<{
  assignment: TeachingAssignment
}>()

const { can } = useRoleGuard()
const queryClient = useQueryClient()
const weightDialogOpen = ref(false)
const sumatifExpanded = ref(true)

const canManageWeights = computed(() =>
  can('assessment-items.update', 'assessment-items.create'),
)

const weightsQuery = useQuery({
  queryKey: computed(() => teachingQueryKeys.weights(props.assignment.id)),
  queryFn: () => assessmentWeightApi.getWeights(props.assignment.id),
})

const rawWeights = computed(() => weightsQuery.data.value ?? [])
const weightsConfigured = computed(() => rawWeights.value.length > 0)
const partWeights = computed(() => toPartWeights(rawWeights.value))

const sumatifWeight = computed(() =>
  weightsConfigured.value
    ? partWeights.value.SUMATIF
    : DEFAULT_PART_WEIGHTS.SUMATIF,
)
const asasWeight = computed(() =>
  weightsConfigured.value
    ? partWeights.value.FINAL
    : DEFAULT_PART_WEIGHTS.FINAL,
)
const sumatifShares = computed(() => toSumatifShares(rawWeights.value))

function toggleSumatif(row: WeightRow) {
  if (!row.isGroup) return
  sumatifExpanded.value = !sumatifExpanded.value
}

const visibleRows = computed<WeightRow[]>(() => {
  const rows: WeightRow[] = [
    {
      id: 'sumatif',
      no: '1',
      name: 'Sumatif',
      weight: `${sumatifWeight.value}%`,
      isGroup: true,
      isChild: false,
    },
  ]

  if (sumatifExpanded.value) {
    SUMATIF_TYPES.forEach((type, idx) => {
      const share = sumatifShares.value[type] ?? 0
      rows.push({
        id: `sumatif-${type}`,
        no: `${String.fromCharCode(97 + idx)}.`,
        name: ASSESSMENT_TYPE_LABELS[type],
        weight: share > 0 ? `${share}%` : '-',
        isGroup: false,
        isChild: true,
      })
    })
  }

  rows.push({
    id: 'asas',
    no: '2',
    name: 'ASAS',
    weight: `${asasWeight.value}%`,
    isGroup: false,
    isChild: false,
  })
  return rows
})

const columns = createTeachingWeightColumns(
  () => sumatifExpanded.value,
  toggleSumatif,
)

async function handleWeightsSaved() {
  await queryClient.invalidateQueries({
    queryKey: teachingQueryKeys.weights(props.assignment.id),
  })
  await queryClient.invalidateQueries({
    queryKey: teachingQueryKeys.finalScore(
      props.assignment.classroomId,
      props.assignment.subjectId,
      props.assignment.semesterId,
    ),
  })
}
</script>

<template>
  <Card gap="none">
    <CardHeader standard>
      <CardTitle size="md">Bobot Penilaian</CardTitle>
      <Button
        v-if="canManageWeights"
        variant="outline"
        @click="weightDialogOpen = true"
      >
        <SlidersHorizontal />
        Atur Bobot
      </Button>
    </CardHeader>

    <CardContent variant="standard">
      <DataTable
        mobile="cards"
        :columns="columns"
        :data="visibleRows"
        :is-loading="weightsQuery.isPending.value"
        item-label="komponen bobot"
        hide-pagination
        :row-clickable="(row: WeightRow) => row.isGroup"
        @row-click="toggleSumatif"
      >
        <template #footer>
          <TableRow
            :class="
              visibleRows.length % 2 === 0
                ? 'bg-card hover:bg-table-stripe-hover'
                : 'bg-table-stripe hover:bg-table-stripe-hover'
            "
          >
            <TableCell
              :colspan="3"
              class="px-4 py-1 text-right font-medium"
            >
              Total
            </TableCell>
            <TableCell class="px-4 py-1 text-center font-medium">
              {{ sumatifWeight + asasWeight }}%
            </TableCell>
          </TableRow>
        </template>
        <template #empty>
          <DataTableEmpty message="Belum ada pengaturan bobot." />
        </template>
      </DataTable>
    </CardContent>
  </Card>

  <AssessmentWeightDialog
    v-model:open="weightDialogOpen"
    :teaching-assignment-id="assignment.id"
    :subject-name="assignment.subject?.name"
    :classroom-code="classroomLabel(assignment)"
    @saved="handleWeightsSaved"
  />
</template>
