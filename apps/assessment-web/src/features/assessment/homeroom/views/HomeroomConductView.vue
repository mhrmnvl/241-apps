<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useMutation, useQueryClient } from '@tanstack/vue-query'
import { Filter, Loader2, Save } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { toast } from 'vue-sonner'
import { usePredicateWords } from '@/features/assessment/rapor-format'
import { notifyAssessmentError } from '@/shared/api/errorMessage'
import { homeroomApi } from '../api/homeroomApi'
import HomeroomScopeFilterDialog from '../components/HomeroomScopeFilterDialog.vue'
import HomeroomScopeFilters from '../components/HomeroomScopeFilters.vue'
import {
  createHomeroomConductColumns,
  type HomeroomConductField,
} from '../components/homeroomConductColumns'
import { useHomeroomData } from '../composables/useHomeroomData'
import { homeroomKeys } from '../queryKeys'
import {
  toHomeroomStudentInput,
  type HomeroomStudentRow,
  type PredicateLetter,
} from '../types'

type ConductDraft = Record<HomeroomConductField, PredicateLetter | null>

const { can } = useRoleGuard()
const { predicateOptions } = usePredicateWords()
const queryClient = useQueryClient()
const selectedStudentId = ref<string | null>(null)
const search = ref('')
const filterOpen = ref(false)
const draft = ref<Record<string, ConductDraft>>({})

const hr = useHomeroomData(selectedStudentId, {
  includeScores: false,
  includeIdentity: false,
  shared: true,
})
const canEdit = computed(
  () =>
    can('homeroom-records.manage', 'homeroom-records.manage-all') &&
    !hr.isLocked.value,
)

watch([() => hr.rows.value, hr.classroomId], () => {
  draft.value = {}
})

const isDirty = computed(() => Object.keys(draft.value).length > 0)

function readValue(
  row: HomeroomStudentRow,
  field: HomeroomConductField,
): PredicateLetter | null {
  const entry = draft.value[row.enrollmentId]
  return entry ? entry[field] : (row[field] ?? null)
}

function updateField(
  row: HomeroomStudentRow,
  field: HomeroomConductField,
  nextVal: PredicateLetter | null,
) {
  const current: ConductDraft = draft.value[row.enrollmentId] ?? {
    worshipConduct: row.worshipConduct ?? null,
    moralConduct: row.moralConduct ?? null,
    diligence: row.diligence ?? null,
  }
  const updated: ConductDraft = { ...current, [field]: nextVal }
  const unchanged =
    updated.worshipConduct === (row.worshipConduct ?? null) &&
    updated.moralConduct === (row.moralConduct ?? null) &&
    updated.diligence === (row.diligence ?? null)
  if (unchanged) {
    const next = { ...draft.value }
    delete next[row.enrollmentId]
    draft.value = next
    return
  }
  draft.value = { ...draft.value, [row.enrollmentId]: updated }
}

const filteredRows = computed(() => {
  const keyword = search.value.trim().toLowerCase()
  if (!keyword) return hr.rows.value
  return hr.rows.value.filter((row) =>
    `${row.studentName ?? ''} ${row.studentNis ?? ''} ${row.studentNisn ?? ''}`
      .toLowerCase()
      .includes(keyword),
  )
})

const columns = createHomeroomConductColumns({
  canEdit: () => canEdit.value,
  predicateOptions: () => predicateOptions.value,
  readValue,
  onUpdate: updateField,
})

const saveMutation = useMutation({
  mutationFn: async () => {
    const classroomId = hr.classroomId.value
    if (!classroomId) return
    const inputs = hr.rows.value
      .filter((row) => Boolean(draft.value[row.enrollmentId]))
      .map((row) =>
        toHomeroomStudentInput({ ...row, ...draft.value[row.enrollmentId] }),
      )
    if (inputs.length === 0) return
    await homeroomApi.saveData(
      classroomId,
      inputs,
      hr.selectedSemesterId.value || undefined,
    )
  },
  onSuccess: async () => {
    toast.success('Sikap siswa berhasil disimpan.')
    draft.value = {}
    await queryClient.invalidateQueries({ queryKey: homeroomKeys.all })
  },
  onError: (err) => notifyAssessmentError(err, 'Gagal menyimpan sikap siswa.'),
})

useBreadcrumbs(() => [
  { title: 'Tugas Tambahan', href: '#' },
  { title: 'Wali Kelas', href: '#' },
  { title: 'Sikap Siswa', href: '/class-teacher/conduct' },
])
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Sikap Siswa</CardTitle>
      </CardHeader>

      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <DataTable
          mobile="cards"
          :columns="columns"
          :data="filteredRows"
          :is-loading="hr.loading.value"
          item-label="siswa"
          hide-pagination
        >
          <template
            v-if="hr.showFilters.value"
            #filters
          >
            <HomeroomScopeFilters />
          </template>
          <template #header-right>
            <SearchInput
              v-model="search"
              class="sm:w-48"
              label="Cari nama, NIS, NISN"
            />
          </template>
          <template #mobile-toolbar>
            <SearchInput
              v-model="search"
              class="w-full"
              label="Cari nama, NIS, NISN"
            />
          </template>
          <template
            v-if="hr.showFilters.value"
            #mobile-filter
          >
            <Button
              variant="outline"
              class="shrink-0"
              @click="filterOpen = true"
            >
              <Filter />
              Filter
            </Button>
          </template>
          <template #empty>
            <DataTableEmpty
              :message="
                !hr.classroomId.value
                  ? 'Pilih tingkat dan kelas terlebih dahulu.'
                  : search.trim()
                    ? 'Tidak ada siswa yang cocok dengan pencarian.'
                    : 'Belum ada siswa terdaftar.'
              "
            />
          </template>
        </DataTable>
      </CardContent>

      <CardFooter v-if="canEdit && hr.rows.value.length > 0">
        <Button
          :disabled="saveMutation.isPending.value || !isDirty"
          @click="saveMutation.mutate()"
        >
          <Loader2
            v-if="saveMutation.isPending.value"
            class="animate-spin"
          />
          <Save v-else />
          Simpan
        </Button>
      </CardFooter>
      <CardFooter
        v-else
        plain
      />
    </Card>

    <HomeroomScopeFilterDialog
      v-if="hr.showFilters.value"
      v-model:open="filterOpen"
    />
  </div>
</template>
