<script setup lang="ts">
import { computed } from 'vue'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import type { CocurricularLevel, CocurricularStudent } from '../types'
import { createCocurricularStudentColumns } from './cocurricularColumns'

const props = defineProps<{
  students: CocurricularStudent[]
  loading: boolean
  canManage: boolean
  activityId: string | null
  levelOf: (row: CocurricularStudent) => CocurricularLevel | null
}>()

const emit = defineEmits<{
  setLevel: [row: CocurricularStudent, level: CocurricularLevel | null]
}>()

const search = defineModel<string>('search', { required: true })

const columns = computed(() =>
  createCocurricularStudentColumns({
    canManage: () => props.canManage,
    activityId: () => props.activityId,
    levelOf: props.levelOf,
    onSetLevel: (row, level) => emit('setLevel', row, level),
  }),
)

const keyword = computed(() => search.value.trim().toLocaleLowerCase('id'))
const shownStudents = computed(() =>
  keyword.value
    ? props.students.filter((s) =>
        [s.studentName, s.studentNis, s.studentNisn].some((v) =>
          (v ?? '').toLocaleLowerCase('id').includes(keyword.value),
        ),
      )
    : props.students,
)
</script>

<template>
  <DataTable
    mobile="cards"
    :columns="columns"
    :data="shownStudents"
    :is-loading="loading"
    item-label="siswa"
    hide-pagination
  >
    <template #header-right>
      <SearchInput
        v-model="search"
        class="sm:w-48"
        label="Cari siswa"
      />
    </template>
    <template #mobile-toolbar>
      <SearchInput
        v-model="search"
        label="Cari siswa"
        class="w-full"
      />
    </template>
    <template #empty>
      <DataTableEmpty
        :message="
          keyword
            ? 'Tidak ada siswa yang cocok dengan pencarian.'
            : 'Belum ada siswa di kelas ini.'
        "
      />
    </template>
  </DataTable>
</template>
