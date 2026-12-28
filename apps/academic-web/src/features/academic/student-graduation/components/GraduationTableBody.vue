<script setup lang="ts">
import { Filter, Users } from '@lucide/vue'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { TableBody, TableCell, TableRow } from '@mts241alikhlash/ui/table'
import { computed } from 'vue'
import { useLibraryClearance } from '../composables/useLibraryClearance'
import type { GraduationCandidate, GraduationStudentDecision } from '../types'

const props = defineProps<{
  isLoading?: boolean
  filterClass: string
  candidates: GraduationCandidate[]
  selectedIds: Set<string>
  decisions: Map<string, GraduationStudentDecision>
  canCreate: boolean
}>()

const emit = defineEmits<{
  toggle: [studentId: string]
  setDecision: [studentId: string, action: string]
}>()

const { libraryNotes, hasLibraryError } = useLibraryClearance(
  computed(() => props.candidates[0]?.classroomId ?? ''),
)
</script>

<template>
  <TableBody>
    <template v-if="isLoading">
      <TableRow
        v-for="i in 5"
        :key="i"
      >
        <TableCell
          v-for="col in 5"
          :key="col"
        >
          <Skeleton class="h-4 w-full" />
        </TableCell>
      </TableRow>
    </template>

    <TableRow v-else-if="!filterClass">
      <TableCell
        colspan="5"
        class="py-12 text-center text-xs text-muted-foreground"
      >
        <Filter class="mx-auto mb-2 size-7 opacity-40" />
        Pilih kelas tingkat akhir pada filter di atas untuk menampilkan daftar
        siswa.
      </TableCell>
    </TableRow>

    <TableRow v-else-if="candidates.length === 0">
      <TableCell
        colspan="5"
        class="py-10 text-center text-xs text-muted-foreground"
      >
        <Users class="mx-auto mb-2 size-7 opacity-40" />
        Tidak ada siswa yang sesuai dengan filter pencarian.
      </TableCell>
    </TableRow>

    <TableRow
      v-for="candidate in candidates"
      v-else
      :key="candidate.studentId"
      :class="{
        'bg-destructive-soft':
          decisions.get(candidate.studentId)?.approved === false,
      }"
    >
      <TableCell class="px-3">
        <Checkbox
          :model-value="selectedIds.has(candidate.studentId)"
          :disabled="!canCreate"
          @update:model-value="emit('toggle', candidate.studentId)"
        />
      </TableCell>
      <TableCell class="text-center text-xs">{{ candidate.nis }}</TableCell>
      <TableCell>
        <div class="text-xs font-semibold">{{ candidate.studentName }}</div>
        <div
          v-if="decisions.get(candidate.studentId)?.declineReason"
          class="mt-0.5 text-xs text-destructive italic"
        >
          Alasan: {{ decisions.get(candidate.studentId)?.declineReason }}
        </div>
        <div
          v-if="candidate.previousHold"
          class="mt-0.5 text-xs text-warning"
        >
          Ditahan {{ candidate.previousHold.academicYearName }}:
          {{ candidate.previousHold.reason }}
        </div>
        <div
          v-if="libraryNotes.has(candidate.studentId)"
          data-test="library-note"
          class="mt-0.5 text-xs text-warning"
        >
          {{ libraryNotes.get(candidate.studentId) }}
        </div>
      </TableCell>
      <TableCell class="text-center text-xs">
        {{ candidate.classroomName }}
      </TableCell>
      <TableCell class="text-center">
        <Select
          :model-value="
            decisions.get(candidate.studentId)?.approved === false
              ? 'HOLD'
              : 'GRADUATE'
          "
          :disabled="!canCreate"
          @update:model-value="
            emit('setDecision', candidate.studentId, String($event))
          "
        >
          <SelectTrigger class="w-full">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="GRADUATE">Lulus</SelectItem>
            <SelectItem value="HOLD">Tidak Lulus</SelectItem>
          </SelectContent>
        </Select>
      </TableCell>
    </TableRow>

    <TableRow v-if="hasLibraryError">
      <TableCell
        colspan="5"
        role="alert"
        class="text-center text-xs text-destructive"
      >
        Pinjaman buku perpustakaan belum dapat diperiksa.
      </TableCell>
    </TableRow>
  </TableBody>
</template>
