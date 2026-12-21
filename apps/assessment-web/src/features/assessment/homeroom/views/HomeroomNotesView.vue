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
import { notifyAssessmentError } from '@/shared/api/errorMessage'
import { homeroomApi } from '../api/homeroomApi'
import HomeroomNoteDialog from '../components/HomeroomNoteDialog.vue'
import HomeroomScopeFilterDialog from '../components/HomeroomScopeFilterDialog.vue'
import HomeroomScopeFilters from '../components/HomeroomScopeFilters.vue'
import { createHomeroomNotesColumns } from '../components/homeroomTableColumns'
import { useHomeroomData } from '../composables/useHomeroomData'
import { homeroomKeys } from '../queryKeys'
import { toHomeroomStudentInput, type HomeroomStudentRow } from '../types'

const { can } = useRoleGuard()
const queryClient = useQueryClient()
const selectedStudentId = ref<string | null>(null)
const search = ref('')
const filterOpen = ref(false)
const draft = ref<Record<string, string | null>>({})
const dialogOpen = ref(false)
const dialogTarget = ref<HomeroomStudentRow | null>(null)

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

function readNote(row: HomeroomStudentRow): string {
  if (row.enrollmentId in draft.value) {
    return draft.value[row.enrollmentId] ?? ''
  }
  return row.homeroomNote ?? ''
}

function openDialog(row: HomeroomStudentRow) {
  dialogTarget.value = row
  dialogOpen.value = true
}

function handleNoteSave(enrollmentId: string, note: string) {
  draft.value = { ...draft.value, [enrollmentId]: note || null }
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

const columns = createHomeroomNotesColumns({
  canEdit: () => canEdit.value,
  readNote,
  onOpenDialog: openDialog,
})

const saveMutation = useMutation({
  mutationFn: async () => {
    const classroomId = hr.classroomId.value
    if (!classroomId) return
    const inputs = hr.rows.value
      .filter((row) => row.enrollmentId in draft.value)
      .map((row) =>
        toHomeroomStudentInput({
          ...row,
          homeroomNote: draft.value[row.enrollmentId] ?? null,
        }),
      )
    if (inputs.length === 0) return
    await homeroomApi.saveData(
      classroomId,
      inputs,
      hr.selectedSemesterId.value || undefined,
    )
  },
  onSuccess: async () => {
    toast.success('Catatan wali kelas berhasil disimpan.')
    draft.value = {}
    await queryClient.invalidateQueries({ queryKey: homeroomKeys.all })
  },
  onError: (err) =>
    notifyAssessmentError(err, 'Gagal menyimpan catatan wali kelas.'),
})

useBreadcrumbs(() => [
  { title: 'Tugas Tambahan', href: '#' },
  { title: 'Wali Kelas', href: '#' },
  { title: 'Catatan Wali Kelas', href: '/class-teacher/notes' },
])
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Catatan Wali Kelas</CardTitle>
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
          :page-size="500"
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

    <HomeroomNoteDialog
      v-model:open="dialogOpen"
      :target="dialogTarget"
      :initial-note="dialogTarget ? readNote(dialogTarget) : ''"
      @save="handleNoteSave"
    />

    <HomeroomScopeFilterDialog
      v-if="hr.showFilters.value"
      v-model:open="filterOpen"
    />
  </div>
</template>
