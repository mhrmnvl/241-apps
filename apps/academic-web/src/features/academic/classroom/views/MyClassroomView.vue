<script setup lang="ts">
import { computed } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { School } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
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
  <PageCard :title="data ? `Kelas ${data.classroom.code}` : 'Kelas Saya'">
    <div
      v-if="query.isPending.value && canReadOwn"
      class="space-y-4"
    >
      <div class="grid grid-cols-1 gap-4 lg:grid-cols-2">
        <Skeleton class="h-44 w-full" />
        <Skeleton class="h-44 w-full" />
      </div>
      <Skeleton class="h-56 w-full" />
    </div>

    <ServiceUnavailable
      v-else-if="query.isError.value"
      subject="Data kelas"
      message="Terjadi kesalahan saat mengambil informasi kelas Anda."
      :retry="() => void query.refetch()"
      :is-retrying="query.isFetching.value"
    />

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
        <Card gap="none">
          <CardHeader standard>
            <CardTitle size="md">Informasi Kelas</CardTitle>
          </CardHeader>
          <CardContent variant="standard">
            <dl class="grid gap-x-6 gap-y-3 sm:grid-cols-2">
              <div>
                <dt class="text-muted-foreground">Nama</dt>
                <dd class="font-medium">
                  {{
                    data.classroom.displayName
                      ? `${data.classroom.displayName} (${data.classroom.code})`
                      : data.classroom.code
                  }}
                </dd>
              </div>
              <div>
                <dt class="text-muted-foreground">Tingkat</dt>
                <dd class="font-medium">
                  {{ gradeText(data.classroom.grade?.name) }}
                </dd>
              </div>
              <div>
                <dt class="text-muted-foreground">Tahun Ajaran</dt>
                <dd class="font-medium">
                  {{ data.classroom.academicYear?.name ?? '-' }}
                </dd>
              </div>
              <div>
                <dt class="text-muted-foreground">Wali Kelas</dt>
                <dd
                  :class="
                    supervisor ? 'font-medium' : 'text-muted-foreground italic'
                  "
                >
                  {{
                    supervisor
                      ? formatEntityName(supervisor)
                      : 'Belum ditentukan'
                  }}
                </dd>
              </div>
            </dl>
          </CardContent>
        </Card>

        <Card gap="none">
          <CardHeader standard>
            <CardTitle size="md">Struktur Kelas</CardTitle>
          </CardHeader>
          <CardContent variant="standard">
            <p
              v-if="committee(data.structure).length === 0"
              class="text-muted-foreground"
            >
              Struktur kelas belum disusun untuk semester ini.
            </p>
            <dl
              v-else
              class="grid gap-x-6 gap-y-3 sm:grid-cols-2"
            >
              <div
                v-for="seat in committee(data.structure)"
                :key="seat.role"
              >
                <dt class="text-muted-foreground">{{ seat.role }}</dt>
                <dd class="font-medium">
                  {{
                    seat.student?.user?.profile?.name
                      ? formatEntityName(seat.student.user.profile.name)
                      : '-'
                  }}
                </dd>
              </div>
            </dl>
          </CardContent>
        </Card>
      </div>

      <MyClassroomMembersCard :classmates="data.classmates" />
    </template>
  </PageCard>
</template>
