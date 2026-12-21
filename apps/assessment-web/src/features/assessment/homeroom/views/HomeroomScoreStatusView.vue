<script setup lang="ts">
import { ref } from 'vue'
import { Filter, Loader2, Lock, LockOpen } from '@lucide/vue'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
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
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import HomeroomScopeFilterDialog from '../components/HomeroomScopeFilterDialog.vue'
import HomeroomScopeFilters from '../components/HomeroomScopeFilters.vue'
import {
  createHomeroomScoreStatusColumns,
  type ScoreStatusRow,
} from '../components/homeroomScoreStatusColumns'
import { useHomeroomScoreStatus } from '../composables/useHomeroomScoreStatus'

const state = useHomeroomScoreStatus()
const filterOpen = ref(false)

const columns = createHomeroomScoreStatusColumns({
  isExpanded: state.isExpanded,
  onToggle: state.toggleGroup,
})

useBreadcrumbs(() => [
  { title: 'Tugas Tambahan', href: '#' },
  { title: 'Wali Kelas', href: '#' },
  { title: 'Status Nilai', href: '/class-teacher/score-status' },
])
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Status Nilai</CardTitle>
        <Button
          v-if="state.canManageLock.value"
          :variant="state.locked.value ? 'outline' : 'default'"
          :disabled="!state.classroomId.value || state.locking.value"
          @click="state.lockDialogOpen.value = true"
        >
          <Loader2
            v-if="state.locking.value"
            class="animate-spin"
          />
          <LockOpen v-else-if="state.locked.value" />
          <Lock v-else />
          {{ state.locked.value ? 'Buka Kunci Nilai' : 'Kunci Nilai' }}
        </Button>
      </CardHeader>

      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <DataTable
          mobile="cards"
          :columns="columns"
          :data="state.visibleRows.value"
          :is-loading="state.loading.value"
          item-label="mata pelajaran"
          hide-pagination
          :page-size="500"
          :row-clickable="(row: ScoreStatusRow) => row.isGroup"
          @row-click="state.toggleGroup"
        >
          <template
            v-if="state.showFilters.value"
            #filters
          >
            <HomeroomScopeFilters />
          </template>
          <template #header-right>
            <SearchInput
              v-model="state.search.value"
              class="sm:w-48"
              label="Cari mapel atau guru"
            />
          </template>
          <template #mobile-toolbar>
            <SearchInput
              v-model="state.search.value"
              class="w-full"
              label="Cari mapel atau guru"
            />
          </template>
          <template
            v-if="state.showFilters.value"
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
                !state.classroomId.value
                  ? 'Pilih tingkat dan kelas terlebih dahulu.'
                  : state.search.value.trim()
                    ? 'Tidak ada mata pelajaran yang cocok dengan pencarian.'
                    : 'Belum ada mata pelajaran untuk kelas ini.'
              "
            />
          </template>
        </DataTable>
      </CardContent>
      <CardFooter plain />
    </Card>

    <HomeroomScopeFilterDialog
      v-if="state.showFilters.value"
      v-model:open="filterOpen"
    />

    <AlertDialog v-model:open="state.lockDialogOpen.value">
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>
            {{
              state.locked.value
                ? 'Buka kunci nilai kelas?'
                : 'Kunci nilai kelas?'
            }}
          </AlertDialogTitle>
          <AlertDialogDescription>
            {{
              state.locked.value
                ? 'Guru pengampu akan dapat mengubah dan mengirim ulang nilai kelas ini, dan status terbit rapor kelas dibatalkan.'
                : 'Nilai semua mata pelajaran di kelas ini akan dikunci dan disimpan ke riwayat rapor sistem.'
            }}
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel :disabled="state.locking.value">
            Batal
          </AlertDialogCancel>
          <AlertDialogAction
            :disabled="state.locking.value"
            @click="state.confirmToggleLock"
          >
            {{ state.locked.value ? 'Buka Kunci' : 'Kunci Nilai' }}
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  </div>
</template>
