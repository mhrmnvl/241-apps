<script setup lang="ts">
import { computed, nextTick, toRefs, watch } from 'vue'
import { Filter, Users } from '@lucide/vue'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from '@mts241alikhlash/ui/table'
import { usePromotionTable } from '../composables/usePromotionTable'
import type {
  PromotionClassroom,
  PromotionRecommendationItem,
  PromotionStudentDecision,
} from '../types'
import PromotionDeclineDialog from './PromotionDeclineDialog.vue'
import PromotionStudentRow from './PromotionStudentRow.vue'
import PromotionTableToolbar from './PromotionTableToolbar.vue'

const props = defineProps<{
  recommendations: PromotionRecommendationItem[]
  isLoading?: boolean
  targetClassrooms?: PromotionClassroom[]
  targetAcademicYearId?: string
  passingScore?: number
}>()

const emit = defineEmits<{
  'update:decisions': [decisions: PromotionStudentDecision[]]
  'update:filterClass': [cls: string]
}>()

const { recommendations } = toRefs(props)
const recommendationsRef = computed(() => recommendations.value ?? [])
const targetYearIdRef = computed(() => props.targetAcademicYearId ?? '')

const table = usePromotionTable(
  recommendationsRef,
  (decisions) => {
    emit('update:decisions', decisions)
  },
  targetYearIdRef,
)

watch(table.filterClass, (cls) => emit('update:filterClass', cls))

function targetOptionsFor(
  row: PromotionRecommendationItem,
): PromotionClassroom[] {
  const decision = table.getDecision(row.studentId)
  const wantedGrade =
    decision && !decision.approved ? row.sourceLevel : row.targetLevel
  if (!wantedGrade) return []
  return (props.targetClassrooms ?? []).filter(
    (classroom) => classroom.grade.name === wantedGrade,
  )
}

const bulkTargetOptions = computed(() => {
  const chosen = table.selectedVisibleRows.value
  if (chosen.length === 0) return []
  const grades = new Set(
    chosen.map((row) => {
      const decision = table.getDecision(row.studentId)
      return decision && !decision.approved ? row.sourceLevel : row.targetLevel
    }),
  )
  if (grades.size !== 1) return []
  const [grade] = [...grades]
  if (!grade) return []
  return (props.targetClassrooms ?? []).filter(
    (classroom) => classroom.grade.name === grade,
  )
})

function handleDecision(studentId: string, action: string) {
  if (action !== 'REPEAT') {
    table.approveStudent(studentId)
    return
  }
  void nextTick(() => table.openDeclineDialog(studentId))
}
</script>

<template>
  <div class="space-y-4">
    <PromotionTableToolbar
      v-model:filter-class="table.filterClass.value"
      v-model:filter-status="table.filterStatus.value"
      v-model:search-query="table.searchQuery.value"
      :unique-classes="table.uniqueClasses.value"
      :selected-count="table.selectedIds.value.size"
      :bulk-target-options="bulkTargetOptions"
      @bulk-approve="table.bulkApprove"
      @bulk-decline="table.bulkDecline"
      @bulk-target="table.setTargetClassroomForSelected"
    />

    <div class="overflow-x-auto rounded-xl border bg-background shadow-xs">
      <Table class="min-w-[850px]">
        <TableHeader class="bg-muted/50">
          <TableRow>
            <TableHead class="w-[36px] px-3">
              <Checkbox
                :model-value="table.allVisibleSelected.value"
                :disabled="table.filteredRows.value.length === 0"
                @update:model-value="table.toggleSelectAll"
              />
            </TableHead>
            <TableHead class="w-[110px] text-center text-xs font-semibold">
              NIS
            </TableHead>
            <TableHead class="text-left text-xs font-semibold">Nama</TableHead>
            <TableHead class="w-[70px] text-center text-xs font-semibold">
              Nilai
            </TableHead>
            <TableHead class="w-[120px] text-center text-xs font-semibold">
              Rekomendasi
            </TableHead>
            <TableHead class="w-[100px] text-center text-xs font-semibold">
              Kelas Asal
            </TableHead>
            <TableHead class="w-[120px] text-center text-xs font-semibold">
              Kelas Tujuan
            </TableHead>
            <TableHead class="w-[130px] text-center text-xs font-semibold">
              Keputusan
            </TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          <template v-if="isLoading">
            <TableRow
              v-for="i in 6"
              :key="i"
            >
              <TableCell
                v-for="col in 8"
                :key="col"
                class="py-3"
              >
                <Skeleton class="mx-auto h-4 w-full" />
              </TableCell>
            </TableRow>
          </template>

          <TableRow v-else-if="!table.filterClass.value">
            <TableCell
              :colspan="8"
              class="py-12 text-center"
            >
              <div
                class="flex flex-col items-center gap-2 text-muted-foreground"
              >
                <Filter class="size-8 opacity-40" />
                <p class="text-xs font-medium text-foreground">
                  Pilih kelas terlebih dahulu
                </p>
                <p class="max-w-sm text-xs">
                  Silakan pilih salah satu kelas pada filter di atas untuk
                  menampilkan dan memproses kenaikan kelas siswa.
                </p>
              </div>
            </TableCell>
          </TableRow>

          <TableRow v-else-if="table.filteredRows.value.length === 0">
            <TableCell
              :colspan="8"
              class="py-12 text-center"
            >
              <div
                class="flex flex-col items-center gap-2 text-muted-foreground"
              >
                <Users class="size-8 opacity-40" />
                <p class="text-xs font-medium text-foreground">
                  Tidak ada siswa yang sesuai dengan filter pencarian
                </p>
              </div>
            </TableCell>
          </TableRow>

          <PromotionStudentRow
            v-for="row in table.filteredRows.value"
            v-else
            :key="row.studentId"
            :row="row"
            :decision="table.getDecision(row.studentId)"
            :selected="table.selectedIds.value.has(row.studentId)"
            :target-options="targetOptionsFor(row)"
            :passing-score="passingScore"
            @toggle-select="table.toggleSelect(row.studentId)"
            @set-target-classroom="
              table.setTargetClassroom(row.studentId, $event)
            "
            @set-decision="handleDecision(row.studentId, $event)"
          />
        </TableBody>
      </Table>
    </div>

    <PromotionDeclineDialog
      v-model:open="table.showDeclineDialog.value"
      v-model:reason="table.declineReason.value"
      @confirm="table.handleConfirmDeclineModal"
    />
  </div>
</template>
