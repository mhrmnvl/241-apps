<script setup lang="ts">
import { computed, ref } from 'vue'
import {
  AlertCircle,
  ArrowRightLeft,
  Plus,
  Settings,
  Trash2,
  Users,
  X,
} from '@lucide/vue'
import { DataTable } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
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
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from '@mts241alikhlash/ui/empty'
import type { ClassroomEnrollment } from '../types'
import {
  baseEnrollmentColumns,
  selectEnrollmentColumn,
} from './enrollmentColumns'

const props = defineProps<{
  classroomEnrollments: ClassroomEnrollment[]
  capacity: number
  manageLoading: boolean
  canRead: boolean
  canCreate: boolean
  canUpdate: boolean
  canDelete: boolean
}>()

const emit = defineEmits<{
  addStudent: []
  transferStudents: [enrollments: ClassroomEnrollment[]]
  unenrollStudents: [enrollments: ClassroomEnrollment[]]
}>()

const isManaging = ref(false)
const confirmUnenrollOpen = ref(false)
const selectedEnrollments = ref<ClassroomEnrollment[]>([])

const canManageAny = computed(() => props.canUpdate || props.canDelete)
const enrollmentColumns = computed(() =>
  isManaging.value
    ? [selectEnrollmentColumn, ...baseEnrollmentColumns]
    : baseEnrollmentColumns,
)

function toggleManageMode() {
  isManaging.value = !isManaging.value
  selectedEnrollments.value = []
}

function confirmBulkUnenroll() {
  confirmUnenrollOpen.value = false
  emit('unenrollStudents', [...selectedEnrollments.value])
}

defineExpose({
  resetSelection: () => {
    selectedEnrollments.value = []
    isManaging.value = false
  },
})
</script>

<template>
  <Card gap="none">
    <CardHeader standard>
      <div class="flex items-center gap-2">
        <Users class="size-4 text-muted-foreground" />
        <CardTitle size="md">Siswa Terdaftar</CardTitle>
        <Badge
          :variant="
            classroomEnrollments.length >= capacity
              ? 'destructive'
              : 'secondary'
          "
        >
          {{ classroomEnrollments.length }} / {{ capacity }}
        </Badge>
      </div>

      <div
        v-if="canRead && (canManageAny || canCreate)"
        class="flex flex-wrap items-center gap-2"
      >
        <template v-if="isManaging">
          <Button
            v-if="canUpdate && selectedEnrollments.length > 0"
            type="button"
            size="sm"
            variant="outline"
            @click="emit('transferStudents', [...selectedEnrollments])"
          >
            <ArrowRightLeft class="size-4" />
            Pindah Kelas ({{ selectedEnrollments.length }})
          </Button>
          <Button
            v-if="canDelete && selectedEnrollments.length > 0"
            type="button"
            size="sm"
            variant="destructive"
            @click="confirmUnenrollOpen = true"
          >
            <Trash2 class="size-4" />
            Keluarkan ({{ selectedEnrollments.length }})
          </Button>
          <Button
            type="button"
            size="sm"
            variant="outline"
            @click="toggleManageMode"
          >
            <X class="size-4" />
            Selesai
          </Button>
        </template>
        <template v-else>
          <Button
            v-if="canManageAny"
            type="button"
            size="sm"
            variant="outline"
            @click="toggleManageMode"
          >
            <Settings class="size-4" />
            Kelola Siswa
          </Button>
          <Button
            v-if="canCreate"
            type="button"
            size="sm"
            @click="emit('addStudent')"
          >
            <Plus class="size-4" />
            Tambah Siswa
          </Button>
        </template>
      </div>
    </CardHeader>

    <CardContent
      variant="standard"
      class="space-y-4"
    >
      <Alert
        v-if="!canRead"
        role="status"
      >
        <AlertCircle class="size-4" />
        <AlertDescription>
          Daftar siswa terdaftar tidak dapat dimuat karena akun Anda tidak
          memiliki izin membaca data pendaftaran kelas.
        </AlertDescription>
      </Alert>

      <Empty v-else-if="!manageLoading && classroomEnrollments.length === 0">
        <EmptyHeader>
          <EmptyMedia variant="icon">
            <Users class="size-5" />
          </EmptyMedia>
          <EmptyTitle>Belum ada siswa terdaftar di kelas ini</EmptyTitle>
          <EmptyDescription>
            Klik tombol "Tambah Siswa" untuk mendaftarkan siswa.
          </EmptyDescription>
        </EmptyHeader>
      </Empty>

      <DataTable
        v-else
        mobile="cards"
        :columns="enrollmentColumns"
        :data="classroomEnrollments"
        :is-loading="manageLoading"
        :total-items="classroomEnrollments.length"
        :page-size="100"
        filter-column="name"
        filter-placeholder="Cari nama siswa..."
        item-label="siswa"
        hide-per-page
        hide-pagination
        @selection-change="(rows) => (selectedEnrollments = rows)"
      />
    </CardContent>
  </Card>

  <AlertDialog v-model:open="confirmUnenrollOpen">
    <AlertDialogContent>
      <AlertDialogHeader>
        <AlertDialogTitle>Keluarkan Siswa dari Kelas?</AlertDialogTitle>
        <AlertDialogDescription>
          {{ selectedEnrollments.length }} siswa terpilih akan dikeluarkan dari
          kelas ini.
        </AlertDialogDescription>
      </AlertDialogHeader>
      <AlertDialogFooter>
        <AlertDialogCancel @click="confirmUnenrollOpen = false">
          Batal
        </AlertDialogCancel>
        <AlertDialogAction
          class="bg-destructive text-destructive-foreground hover:bg-destructive/90"
          @click="confirmBulkUnenroll"
        >
          Keluarkan
        </AlertDialogAction>
      </AlertDialogFooter>
    </AlertDialogContent>
  </AlertDialog>
</template>
