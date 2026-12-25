<script setup lang="ts">
import { computed, ref } from 'vue'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  SearchInput,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import {
  createMyScoreSubjectColumns,
  groupMyScoresBySubject,
  type MyScoreSubjectGroup,
} from '../components/myScoreColumns'
import MyScoreSubjectPanel from '../components/MyScoreSubjectPanel.vue'
import { useMyScoresQuery } from '../composables/useMyScoresQuery'

const { failure, rows, loading } = useMyScoresQuery()
const search = ref('')
const selectedKey = ref<string | null>(null)

const subjects = computed(() => groupMyScoresBySubject(rows.value))

const filteredSubjects = computed(() => {
  const keyword = search.value.trim().toLocaleLowerCase('id')
  if (!keyword) return subjects.value
  return subjects.value.filter((group) =>
    `${group.subjectName} ${group.teacherName}`
      .toLocaleLowerCase('id')
      .includes(keyword),
  )
})

const selectedSubject = computed(
  () => subjects.value.find((group) => group.key === selectedKey.value) ?? null,
)

function openSubject(group: MyScoreSubjectGroup) {
  selectedKey.value = group.key
}

const columns = createMyScoreSubjectColumns(openSubject)

useBreadcrumbs(() => [
  { title: 'Hasil Belajar', href: '#' },
  { title: 'Nilai', href: '/my/scores' },
  ...(selectedSubject.value
    ? [{ title: selectedSubject.value.subjectName, href: '#' }]
    : []),
])
</script>

<template>
  <PageCard
    :title="selectedSubject ? selectedSubject.subjectName : 'Nilai'"
    :back-label="selectedSubject ? 'Kembali ke Nilai' : undefined"
    @back="selectedKey = null"
  >
    <ServiceUnavailable
      v-if="failure.isLoadingError.value"
      subject="Nilai"
      message="Terjadi gangguan saat mengambil nilai."
      :retry="failure.refetch"
      :is-retrying="failure.isFetching.value"
    />

    <MyScoreSubjectPanel
      v-else-if="selectedSubject"
      :subject="selectedSubject"
    />

    <DataTable
      v-else
      mobile="cards"
      :columns="columns"
      :data="filteredSubjects"
      :is-loading="loading"
      item-label="mata pelajaran"
      hide-pagination
      :row-clickable="() => true"
      @row-click="openSubject"
    >
      <template #header-right>
        <SearchInput
          v-model="search"
          class="sm:w-48"
          label="Cari mapel atau guru"
        />
      </template>
      <template #mobile-toolbar>
        <SearchInput
          v-model="search"
          label="Cari mapel atau guru"
          class="w-full"
        />
      </template>
      <template #empty>
        <DataTableEmpty
          :message="
            search.trim()
              ? 'Tidak ada mata pelajaran yang cocok dengan pencarian.'
              : 'Belum ada penilaian untuk Anda pada semester ini. Nilai muncul di sini setelah guru membuat penilaian dan mengisinya.'
          "
        />
      </template>
    </DataTable>
  </PageCard>
</template>
