<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import {
  BackButton,
  DataTable,
  DataTableEmpty,
  SearchInput,
} from '@mts241alikhlash/ui'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { toast } from 'vue-sonner'
import { assessmentErrorMessage } from '@/shared/api/errorMessage'
import {
  createMyScoreSubjectColumns,
  groupMyScoresBySubject,
  type MyScoreSubjectGroup,
} from '../components/myScoreColumns'
import MyScoreSubjectPanel from '../components/MyScoreSubjectPanel.vue'
import { useMyScoresQuery } from '../composables/useMyScoresQuery'

const { rows, loading, error } = useMyScoresQuery()
const search = ref('')
const selectedKey = ref<string | null>(null)

watch(error, (err) => {
  if (err) {
    toast.error(assessmentErrorMessage(err, 'Gagal memuat nilai Anda.'))
  }
})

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
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <div class="flex min-w-0 items-center gap-3">
          <BackButton
            v-if="selectedSubject"
            label="Kembali ke Nilai"
            @click="selectedKey = null"
          />
          <CardTitle size="lg">
            {{ selectedSubject ? selectedSubject.subjectName : 'Nilai' }}
          </CardTitle>
        </div>
      </CardHeader>

      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <MyScoreSubjectPanel
          v-if="selectedSubject"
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
          :page-size="500"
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
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
