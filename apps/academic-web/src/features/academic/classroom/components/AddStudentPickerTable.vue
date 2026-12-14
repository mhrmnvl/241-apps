<script setup lang="ts">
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
import { formatEntityName } from '@mts241alikhlash/web-shared/utils/utils'
import type { StudentRosterItem } from '@/features/academic/shared/roster/rosterApi'

defineProps<{
  students: StudentRosterItem[]
  selectedIds: Record<string, boolean>
  headerCheckbox: boolean | 'indeterminate'
  loading: boolean
}>()

const emit = defineEmits<{
  toggleAll: [checked: boolean]
  toggleOne: [id: string, checked: boolean]
}>()

function genderLabel(gender?: string | null): string {
  if (gender === 'MALE') return 'L'
  if (gender === 'FEMALE') return 'P'
  return '-'
}
</script>

<template>
  <div class="min-h-0 flex-1 overflow-y-auto rounded-md border">
    <Table>
      <TableHeader>
        <TableRow>
          <TableHead class="w-[50px] px-4 text-center">
            <Checkbox
              :model-value="headerCheckbox"
              aria-label="Pilih semua"
              @update:model-value="(val) => emit('toggleAll', val === true)"
            />
          </TableHead>
          <TableHead class="w-[50px] px-4 text-center">No</TableHead>
          <TableHead class="px-4">NIS</TableHead>
          <TableHead class="px-4">NISN</TableHead>
          <TableHead class="px-4">Nama Siswa</TableHead>
          <TableHead class="px-4">L/P</TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        <template v-if="loading">
          <TableRow
            v-for="i in 5"
            :key="`sk-${i}`"
          >
            <TableCell
              v-for="j in 6"
              :key="j"
              class="px-4 py-2"
            >
              <Skeleton class="h-5 w-full" />
            </TableCell>
          </TableRow>
        </template>
        <template v-else-if="students.length > 0">
          <TableRow
            v-for="(student, idx) in students"
            :key="student.id"
            class="cursor-pointer"
            :class="{ 'bg-primary/5': selectedIds[student.id] }"
            @click="emit('toggleOne', student.id, !selectedIds[student.id])"
          >
            <TableCell
              class="w-[50px] px-4 text-center"
              @click.stop
            >
              <Checkbox
                :model-value="Boolean(selectedIds[student.id])"
                aria-label="Pilih baris"
                @update:model-value="
                  (val) => emit('toggleOne', student.id, val === true)
                "
              />
            </TableCell>
            <TableCell class="w-[50px] px-4 text-center">
              {{ idx + 1 }}
            </TableCell>
            <TableCell class="px-4">{{ student.nis }}</TableCell>
            <TableCell class="px-4">{{ student.nisn }}</TableCell>
            <TableCell class="px-4">
              {{ formatEntityName(student.user.profile?.name ?? '-') }}
            </TableCell>
            <TableCell class="px-4">
              {{ genderLabel(student.user.profile?.gender) }}
            </TableCell>
          </TableRow>
        </template>
        <TableRow v-else>
          <TableCell
            :colspan="6"
            class="h-24 text-center text-muted-foreground"
          >
            Tidak ada siswa ditemukan.
          </TableCell>
        </TableRow>
      </TableBody>
    </Table>
  </div>
</template>
