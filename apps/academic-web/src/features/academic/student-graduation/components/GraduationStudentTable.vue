<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { compareGrades } from '@mts241alikhlash/web-shared/utils/grade'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import {
  Table,
  TableHead,
  TableHeader,
  TableRow,
} from '@mts241alikhlash/ui/table'
import type { GraduationCandidate, GraduationStudentDecision } from '../types'
import GraduationDeclineDialog from './GraduationDeclineDialog.vue'
import GraduationFilterToolbar from './GraduationFilterToolbar.vue'
import GraduationTableBody from './GraduationTableBody.vue'

const props = defineProps<{
  candidates: GraduationCandidate[]
  isLoading?: boolean
}>()

const emit = defineEmits<{
  'update:decisions': [decisions: GraduationStudentDecision[]]
  'update:filterClass': [cls: string]
}>()

const { can } = useRoleGuard()
const canCreate = computed(() => can('graduations.create'))

const searchQuery = ref('')
const filterClass = ref('')
const filterStatus = ref('all')
const selectedIds = ref<Set<string>>(new Set())
const decisions = ref<Map<string, GraduationStudentDecision>>(new Map())
const showDeclineDialog = ref(false)
const declineTarget = ref<string | null>(null)
const declineInitial = ref('')

function emitDecisions() {
  emit('update:decisions', Array.from(decisions.value.values()))
}

const uniqueClasses = computed(() =>
  Array.from(new Set(props.candidates.map((c) => c.classroomName))).sort(
    compareGrades,
  ),
)

const filteredCandidates = computed(() => {
  if (!filterClass.value) return []
  const q = searchQuery.value.trim().toLowerCase()
  return props.candidates.filter((c) => {
    if (c.classroomName !== filterClass.value) return false
    const matchSearch =
      !q ||
      c.studentName.toLowerCase().includes(q) ||
      c.nis.toLowerCase().includes(q)
    const d = decisions.value.get(c.studentId)
    if (filterStatus.value === 'approved' && d?.approved !== true) return false
    if (filterStatus.value === 'declined' && d?.approved !== false) return false
    return matchSearch
  })
})

const allVisibleSelected = computed(
  () =>
    filteredCandidates.value.length > 0 &&
    filteredCandidates.value.every((c) => selectedIds.value.has(c.studentId)),
)

function initDecisions() {
  selectedIds.value = new Set()
  const map = new Map<string, GraduationStudentDecision>()
  if (filterClass.value) {
    for (const item of props.candidates) {
      if (item.classroomName !== filterClass.value) continue
      map.set(
        item.studentId,
        decisions.value.get(item.studentId) ?? {
          studentId: item.studentId,
          approved: true,
        },
      )
    }
  }
  decisions.value = map
  emitDecisions()
}

watch(filterClass, (cls) => {
  emit('update:filterClass', cls)
  initDecisions()
})
watch(() => props.candidates, initDecisions)

function approve(studentId: string) {
  decisions.value.set(studentId, { studentId, approved: true })
  emitDecisions()
}

function openDecline(studentId: string | null) {
  declineTarget.value = studentId
  declineInitial.value = studentId
    ? (decisions.value.get(studentId)?.declineReason ?? '')
    : ''
  showDeclineDialog.value = true
}

function handleConfirmDecline(reason: string) {
  const clean = reason.trim() || undefined
  const targets = declineTarget.value
    ? [declineTarget.value]
    : filteredCandidates.value
        .filter((c) => selectedIds.value.has(c.studentId))
        .map((c) => c.studentId)
  for (const sid of targets) {
    decisions.value.set(sid, {
      studentId: sid,
      approved: false,
      declineReason: clean,
    })
  }
  emitDecisions()
  showDeclineDialog.value = false
}

function setDecision(studentId: string, action: string) {
  if (action === 'HOLD') void nextTick(() => openDecline(studentId))
  else approve(studentId)
}

function handleBulkAction(val: string) {
  if (val === 'approve') {
    for (const c of filteredCandidates.value) {
      if (selectedIds.value.has(c.studentId)) approve(c.studentId)
    }
  } else if (val === 'decline') {
    void nextTick(() => openDecline(null))
  }
}

function toggle(id: string) {
  const next = new Set(selectedIds.value)
  if (next.has(id)) next.delete(id)
  else next.add(id)
  selectedIds.value = next
}

function toggleAllVisible() {
  const next = new Set(selectedIds.value)
  for (const c of filteredCandidates.value) {
    if (allVisibleSelected.value) next.delete(c.studentId)
    else next.add(c.studentId)
  }
  selectedIds.value = next
}
</script>

<template>
  <div class="space-y-4">
    <GraduationFilterToolbar
      v-model:filter-class="filterClass"
      v-model:filter-status="filterStatus"
      v-model:search-query="searchQuery"
      :unique-classes="uniqueClasses"
      :selected-count="selectedIds.size"
      :can-create="canCreate"
      @bulk-action="handleBulkAction"
    />

    <div class="overflow-x-auto rounded-xl border bg-background">
      <Table class="min-w-[650px]">
        <TableHeader class="bg-muted/50">
          <TableRow>
            <TableHead class="w-[36px] px-3">
              <Checkbox
                :model-value="allVisibleSelected"
                :disabled="!canCreate || filteredCandidates.length === 0"
                @update:model-value="toggleAllVisible"
              />
            </TableHead>
            <TableHead class="w-[120px] text-center text-xs">NIS</TableHead>
            <TableHead class="text-xs">Nama Siswa</TableHead>
            <TableHead class="w-[110px] text-center text-xs">Kelas</TableHead>
            <TableHead class="w-[140px] text-center text-xs">
              Keputusan
            </TableHead>
          </TableRow>
        </TableHeader>
        <GraduationTableBody
          :is-loading="isLoading"
          :filter-class="filterClass"
          :candidates="filteredCandidates"
          :selected-ids="selectedIds"
          :decisions="decisions"
          :can-create="canCreate"
          @toggle="toggle"
          @set-decision="setDecision"
        />
      </Table>
    </div>

    <GraduationDeclineDialog
      v-model:open="showDeclineDialog"
      :initial-reason="declineInitial"
      @confirm="handleConfirmDecline"
    />
  </div>
</template>
