<script setup lang="ts">
import { computed, ref } from 'vue'
import { Filter, Send, Undo2 } from '@lucide/vue'
import { toast } from 'vue-sonner'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@mts241alikhlash/ui/alert-dialog'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  ClassroomScopeFilterDialog,
  ClassroomScopeFilters,
} from '@/features/lookup/classroom'
import { buildRaporColumns } from '../components/raporColumns'
import { useRaporList } from '../composables/useRaporList'
import type { ReportCardDto } from '../types'

const state = useRaporList()
const filterOpen = ref(false)
const confirmOpen = ref(false)
const confirmMode = ref<'publish' | 'unpublish'>('publish')

function handleRowToggle(rapor: ReportCardDto) {
  if (
    !rapor.isPublished &&
    (rapor.totalAverage === null || rapor.totalAverage === undefined)
  ) {
    toast.error('Rapor belum bisa diterbitkan karena belum ada nilai.')
    return
  }
  void state.togglePublish(rapor.id, rapor.isPublished)
}

const tableColumns = computed(() =>
  buildRaporColumns({
    canPublish: state.canPublish.value,
    onTogglePublish: handleRowToggle,
  }),
)

function openConfirm() {
  confirmMode.value = state.allPublished.value ? 'unpublish' : 'publish'
  confirmOpen.value = true
}

async function runConfirm() {
  if (confirmMode.value === 'unpublish') await state.unpublishClass()
  else await state.publishClass()
  confirmOpen.value = false
}
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Rapor Siswa</CardTitle>
        <Button
          v-if="state.classroomId.value && state.canPublish.value"
          class="shrink-0"
          :disabled="state.isPublishing.value || state.rows.value.length === 0"
          @click="openConfirm"
        >
          <component
            :is="state.allPublished.value ? Undo2 : Send"
            class="size-4"
          />
          {{ state.allPublished.value ? 'Batalkan' : 'Terbitkan' }}
        </Button>
      </CardHeader>

      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <DataTable
          mobile="cards"
          :columns="tableColumns"
          :data="state.rows.value"
          :is-loading="state.loading.value"
          item-label="rapor"
          filter-column="name"
          filter-placeholder="Cari nama siswa"
          hide-pagination
        >
          <template #filters>
            <ClassroomScopeFilters
              v-model:semester-id="state.selectedSemesterId.value"
              v-model:grade-id="state.selectedGradeId.value"
              v-model:classroom-id="state.selectedClassroomId.value"
              :semesters="state.semesters.value"
              :grade-options="state.gradeOptions.value"
              :classrooms="state.classroomOptions.value"
              without-all
            />
          </template>
          <template #mobile-filter>
            <Button
              variant="outline"
              class="shrink-0"
              @click="filterOpen = true"
            >
              <Filter class="size-4" />
              Filter
            </Button>
          </template>
          <template #empty>
            <DataTableEmpty :message="state.emptyMessage.value" />
          </template>
        </DataTable>
      </CardContent>
      <CardFooter plain />
    </Card>

    <ClassroomScopeFilterDialog
      v-model:open="filterOpen"
      v-model:semester-id="state.selectedSemesterId.value"
      v-model:grade-id="state.selectedGradeId.value"
      v-model:classroom-id="state.selectedClassroomId.value"
      :semesters="state.semesters.value"
      :grade-options="state.gradeOptions.value"
      :classrooms="state.classroomOptions.value"
      without-all
    />

    <AlertDialog
      :open="confirmOpen"
      @update:open="confirmOpen = $event"
    >
      <AlertDialogContent class="border bg-card ring-0">
        <AlertDialogHeader>
          <AlertDialogTitle>
            {{
              confirmMode === 'unpublish'
                ? 'Batalkan Penerbitan Rapor?'
                : 'Terbitkan Rapor?'
            }}
          </AlertDialogTitle>
          <AlertDialogDescription>
            {{
              confirmMode === 'unpublish'
                ? 'Semua rapor yang sudah terbit di kelas ini dikembalikan ke draf dan tidak lagi terlihat oleh siswa dan orang tua. Lanjutkan?'
                : 'Rapor yang sudah punya nilai di kelas ini akan diterbitkan dan langsung terlihat oleh siswa dan orang tua. Lanjutkan?'
            }}
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel :disabled="state.isPublishing.value">
            Batal
          </AlertDialogCancel>
          <AlertDialogAction
            :disabled="state.isPublishing.value"
            @click="runConfirm"
          >
            {{ state.isPublishing.value ? 'Memproses...' : 'Ya, Lanjutkan' }}
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  </div>
</template>
