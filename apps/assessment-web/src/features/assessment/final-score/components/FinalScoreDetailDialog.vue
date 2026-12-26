<script setup lang="ts">
import { formatNumber } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref, watch } from 'vue'
import { DataTable } from '@mts241alikhlash/ui'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { TableCell, TableRow } from '@mts241alikhlash/ui/table'
import type { FinalScoreStudentDto } from '../types'
import FinalScoreItemsTable from './FinalScoreItemsTable.vue'
import {
  buildFinalScoreDetailColumns,
  type FinalScoreDetailSection,
} from './finalScoreDetailColumns'

const props = defineProps<{
  student: FinalScoreStudentDto | null
  subjectName: string
  passingScore: number | null
}>()
const open = defineModel<boolean>('open', { required: true })

const PARTS = [
  ['SUMMATIVE', 'Sumatif', 'summative'],
  ['FINAL', 'ASAS', 'sas'],
] as const

const sections = computed<FinalScoreDetailSection[]>(() => {
  const student = props.student
  if (!student) return []
  return PARTS.map(([type, label, key]) => ({
    type,
    label,
    average: student[key] ?? null,
    typeWeight: student.weights[key],
    items: student.items.filter((item) =>
      type === 'FINAL' ? item.type === 'FINAL' : item.type !== 'FINAL',
    ),
  })).filter((section) => section.items.length > 0)
})

const totalWeight = computed(() =>
  sections.value
    .filter((s) => s.average !== null && s.typeWeight > 0)
    .reduce((sum, s) => sum + s.typeWeight, 0),
)

const contribution = (section: FinalScoreDetailSection) =>
  section.average === null || totalWeight.value === 0 || section.typeWeight <= 0
    ? null
    : (section.average * section.typeWeight) / totalWeight.value

const contributionFormula = (section: FinalScoreDetailSection) => {
  const value = contribution(section)
  return value === null
    ? 'Tidak dihitung'
    : `${formatNumber(section.average)} × ${formatNumber(section.typeWeight)} ÷ ${formatNumber(totalWeight.value)} = ${formatNumber(value)}`
}

const averageWorking = (section: FinalScoreDetailSection) => {
  if (section.average === null) return '-'
  const sum = section.items.reduce((acc, item) => acc + item.value, 0)
  return `${formatNumber(sum)} ÷ ${section.items.length} = ${formatNumber(section.average)}`
}

const summaryRows = computed<FinalScoreDetailSection[]>(() =>
  sections.value.map((section, index) => ({ ...section, no: index + 1 })),
)

const footerRows = computed(() => {
  const complete = props.student?.isComplete
  return [
    {
      label: 'Nilai Akhir',
      value: formatNumber(props.student?.score ?? null),
    },
    { label: 'Predikat', value: props.student?.predicate ?? '-' },
    {
      label: 'Ketuntasan',
      value:
        complete === null || complete === undefined
          ? '-'
          : complete
            ? 'Tuntas'
            : 'Belum tuntas',
    },
  ]
})

const collapsed = ref(new Set<string>())
watch(
  () => props.student,
  () => {
    collapsed.value = new Set()
  },
)

const isExpanded = (section: FinalScoreDetailSection) =>
  !collapsed.value.has(section.type)

function toggleSection(section: FinalScoreDetailSection) {
  const next = new Set(collapsed.value)
  if (next.has(section.type)) next.delete(section.type)
  else next.add(section.type)
  collapsed.value = next
}

const summaryColumns = buildFinalScoreDetailColumns({
  isExpanded,
  toggleSection,
  contribution,
  contributionFormula,
  averageWorking,
})
</script>

<template>
  <Dialog v-model:open="open">
    <DialogContent
      size="xl"
      class="sm:max-w-4xl"
      @open-auto-focus.prevent
    >
      <DialogHeader standard>
        <DialogTitle>{{ student?.studentName ?? 'Siswa' }}</DialogTitle>
        <DialogDescription>
          Rincian perhitungan nilai akhir, sama seperti RDM: setiap nilai
          dibulatkan, nilai kosong dihitung 0.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-4">
        <p
          v-if="sections.length === 0"
          class="text-muted-foreground"
        >
          Belum ada nilai untuk siswa ini.
        </p>
        <DataTable
          v-else
          mobile="cards"
          :columns="summaryColumns"
          :data="summaryRows"
          :row-clickable="() => true"
          :row-expanded="isExpanded"
          hide-pagination
          @row-click="toggleSection"
        >
          <template #expanded="{ row }">
            <FinalScoreItemsTable :items="row.items" />
          </template>
          <template #footer>
            <TableRow
              v-for="(row, index) in footerRows"
              :key="row.label"
              :class="
                (summaryRows.length + index) % 2 === 0
                  ? 'bg-card hover:bg-table-stripe-hover'
                  : 'bg-table-stripe hover:bg-table-stripe-hover'
              "
            >
              <TableCell
                :colspan="7"
                class="px-4 py-1 text-right font-medium"
              >
                {{ row.label }}
              </TableCell>
              <TableCell class="px-4 py-1 text-center font-normal">
                {{ row.value }}
              </TableCell>
            </TableRow>
          </template>
        </DataTable>
      </DialogBody>
    </DialogContent>
  </Dialog>
</template>
