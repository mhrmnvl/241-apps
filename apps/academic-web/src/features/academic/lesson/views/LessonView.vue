<script setup lang="ts">
import { useRouter } from 'vue-router'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { createLessonColumns } from '../components/lessonColumns'
import { useLessonClassrooms } from '../composables/useLessonClassrooms'

const router = useRouter()
const { classrooms, canReadClassrooms, isLoading, isError, refetch } =
  useLessonClassrooms()

const tableColumns = createLessonColumns({
  onManageSchedule: (cls) => {
    void router.push({
      name: 'classroom-schedule-editor',
      params: { classroomId: cls.id },
    })
  },
})
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col p-4 sm:p-6">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Jadwal Pelajaran</CardTitle>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col gap-4 overflow-auto px-4 pt-3 pb-4"
      >
        <Alert
          v-if="!canReadClassrooms"
          role="status"
        >
          <AlertDescription>
            Daftar kelas tidak dapat dimuat karena akun Anda tidak memiliki izin
            membaca data kelas.
          </AlertDescription>
        </Alert>

        <Alert
          v-else-if="isError"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat daftar kelas</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Terjadi kesalahan saat mengambil daftar kelas aktif.</span>
            <Button
              type="button"
              variant="outline"
              size="sm"
              @click="void refetch()"
            >
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

        <DataTable
          v-else
          mobile="cards"
          :columns="tableColumns"
          :data="classrooms"
          :is-loading="isLoading"
          item-label="kelas"
          filter-column="code"
          filter-placeholder="Cari kelas..."
        >
          <template #empty>
            <DataTableEmpty message="Belum ada kelas aktif terdaftar." />
          </template>
        </DataTable>
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
