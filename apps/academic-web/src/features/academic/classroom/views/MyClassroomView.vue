<script setup lang="ts">
import { computed } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { School } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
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
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import { formatEntityName } from '@mts241alikhlash/web-shared/utils/utils'
import { classroomApi } from '../api/classroomApi'
import MyClassroomMembersCard from '../components/MyClassroomMembersCard.vue'
import { resolveMyClassroomSupervisorName } from '../logic/availableStudents'
import type { MyClassroom } from '../types'
import { queryKeys } from '@/shared/queryKeys'

const { can } = useRoleGuard()
const canReadOwn = computed(() => can('classrooms.read-own'))

const query = useQuery({
  queryKey: queryKeys.myClassroom,
  queryFn: () => classroomApi.getMyClassroom(),
  enabled: canReadOwn,
})

const data = computed(() => query.data.value ?? null)
const supervisor = computed(() =>
  resolveMyClassroomSupervisorName(data.value?.supervisor),
)

function committee(structure: MyClassroom['structure']) {
  if (!structure) return []
  return [
    { role: 'Ketua Kelas', student: structure.president },
    { role: 'Wakil Ketua', student: structure.vicePresident },
    { role: 'Sekretaris', student: structure.secretary },
    { role: 'Bendahara', student: structure.treasurer },
  ].filter((seat) => Boolean(seat.student))
}
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col p-4 sm:p-6">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">
          {{ data ? `Kelas ${data.classroom.code}` : 'Kelas Saya' }}
        </CardTitle>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col gap-4 overflow-auto px-4 pt-3 pb-4"
      >
        <div
          v-if="query.isPending.value && canReadOwn"
          class="space-y-4"
        >
          <Skeleton class="h-[72px] w-full rounded-2xl" />
          <div class="grid grid-cols-1 gap-4 lg:grid-cols-2">
            <Skeleton class="h-44 w-full rounded-2xl" />
            <Skeleton class="h-44 w-full rounded-2xl" />
          </div>
          <Skeleton class="h-56 w-full rounded-2xl" />
        </div>

        <Alert
          v-else-if="query.isError.value"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat data kelas</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Terjadi kesalahan saat mengambil informasi kelas Anda.</span>
            <Button
              type="button"
              variant="outline"
              size="sm"
              @click="void query.refetch()"
            >
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

        <Empty v-else-if="!data">
          <EmptyHeader>
            <EmptyMedia variant="icon">
              <School class="size-5" />
            </EmptyMedia>
            <EmptyTitle>Anda belum terdaftar di kelas</EmptyTitle>
            <EmptyDescription>
              Ini terjadi bila pendaftaran Anda pada semester berjalan belum
              diproses. Hubungi wali kelas atau tata usaha.
            </EmptyDescription>
          </EmptyHeader>
        </Empty>

        <template v-else>
          <div class="grid grid-cols-1 gap-4 lg:grid-cols-2">
            <Card
              gap="none"
              class="shadow-none"
            >
              <CardHeader plain>
                <CardTitle size="md">Informasi Kelas</CardTitle>
              </CardHeader>
              <CardContent
                variant="standard"
                class="space-y-3"
              >
                <div class="flex items-center justify-between gap-4">
                  <span class="shrink-0 text-muted-foreground">Nama</span>
                  <span class="text-right font-medium">
                    {{
                      data.classroom.displayName
                        ? `${data.classroom.displayName} (${data.classroom.code})`
                        : data.classroom.code
                    }}
                  </span>
                </div>
                <div class="flex items-center justify-between gap-4">
                  <span class="shrink-0 text-muted-foreground">Tingkat</span>
                  <span class="text-right font-medium">
                    {{ gradeText(data.classroom.grade?.name) }}
                  </span>
                </div>
                <div class="flex items-center justify-between gap-4">
                  <span class="shrink-0 text-muted-foreground">
                    Tahun Ajaran
                  </span>
                  <span class="text-right font-medium">
                    {{ data.classroom.academicYear?.name ?? '-' }}
                  </span>
                </div>
                <div class="flex items-center justify-between gap-4">
                  <span class="shrink-0 text-muted-foreground">Wali Kelas</span>
                  <span
                    :class="[
                      'text-right',
                      supervisor
                        ? 'font-medium'
                        : 'text-muted-foreground italic',
                    ]"
                  >
                    {{
                      supervisor
                        ? formatEntityName(supervisor)
                        : 'Belum ditentukan'
                    }}
                  </span>
                </div>
              </CardContent>
            </Card>

            <Card
              gap="none"
              class="shadow-none"
            >
              <CardHeader plain>
                <CardTitle size="md">Struktur Kelas</CardTitle>
              </CardHeader>
              <CardContent variant="standard">
                <p
                  v-if="committee(data.structure).length === 0"
                  class="text-muted-foreground"
                >
                  Struktur kelas belum disusun untuk semester ini.
                </p>
                <div
                  v-else
                  class="space-y-3"
                >
                  <div
                    v-for="seat in committee(data.structure)"
                    :key="seat.role"
                    class="flex items-center justify-between gap-4"
                  >
                    <span class="shrink-0 text-muted-foreground">
                      {{ seat.role }}
                    </span>
                    <span class="text-right font-medium">
                      {{
                        seat.student?.user?.profile?.name
                          ? formatEntityName(seat.student.user.profile.name)
                          : '-'
                      }}
                    </span>
                  </div>
                </div>
              </CardContent>
            </Card>
          </div>

          <MyClassroomMembersCard :classmates="data.classmates" />
        </template>
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
