<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRoute } from 'vue-router'
import { BookOpen, ClipboardList, Home, Scale } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import {
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from '@mts241alikhlash/ui/empty'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import {
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
} from '@mts241alikhlash/ui/tabs'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import TeachingAssessmentTab from '../components/TeachingAssessmentTab.vue'
import TeachingClassDetailTab from '../components/TeachingClassDetailTab.vue'
import TeachingWeightTab from '../components/TeachingWeightTab.vue'
import { useTeachingClass } from '../composables/useTeachingClass'
import { classroomLabel } from '../logic/groupTeachingAssignments'

const route = useRoute()
const { can } = useRoleGuard()
const canReadAll = computed(() => can('teaching-assignments.read'))

const teachingAssignmentId = computed(() =>
  String(route.params.teachingAssignmentId ?? ''),
)
const activeTab = ref<'beranda' | 'bobot' | 'penilaian'>('beranda')

const {
  assignment,
  summativeItems,
  sasItems,
  loadingAssignment,
  loadingItems,
  failure,
  itemsFailure,
  refreshItems,
} = useTeachingClass(teachingAssignmentId)

const pageTitle = computed(() =>
  assignment.value
    ? `${assignment.value.subject?.name ?? 'Mata Pelajaran'} · Kelas ${classroomLabel(assignment.value)}`
    : 'Kelas Mengajar',
)

useBreadcrumbs(() => [
  {
    title: canReadAll.value ? 'Daftar Kelas Mengajar' : 'Tugas Utama',
    href: canReadAll.value ? '/teaching' : '#',
  },
  ...(assignment.value
    ? [
        {
          title: assignment.value.subject?.name ?? 'Mata Pelajaran',
          href: '#',
        },
        ...(assignment.value.classroom?.grade?.level != null
          ? [
              {
                title: `Tingkat ${assignment.value.classroom.grade.level}`,
                href: '#',
              },
            ]
          : []),
        {
          title: `Kelas ${classroomLabel(assignment.value)}`,
          href: route.path,
        },
      ]
    : [{ title: 'Kelas Mengajar', href: route.path }]),
])
</script>

<template>
  <Tabs
    v-model="activeTab"
    class="flex min-h-0 flex-1 flex-col"
  >
    <PageCard :title="pageTitle">
      <template #actions>
        <TabsList v-if="assignment">
          <TabsTrigger value="beranda">
            <Home />
            Beranda
          </TabsTrigger>
          <TabsTrigger value="bobot">
            <Scale />
            Bobot
          </TabsTrigger>
          <TabsTrigger value="penilaian">
            <ClipboardList />
            Penilaian
          </TabsTrigger>
        </TabsList>
      </template>

      <div
        v-if="loadingAssignment"
        class="space-y-4"
      >
        <Skeleton class="h-10 w-80 rounded-md" />
        <div class="grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
          <Skeleton
            v-for="n in 4"
            :key="n"
            class="h-24 w-full rounded-lg"
          />
        </div>
      </div>

      <ServiceUnavailable
        v-else-if="!assignment && failure.isLoadingError.value"
        subject="Kelas mengajar"
        message="Terjadi kesalahan saat mengambil penugasan mengajar."
        :retry="failure.refetch"
        :is-retrying="failure.isFetching.value"
      />

      <Empty v-else-if="!assignment">
        <EmptyHeader>
          <EmptyMedia variant="icon">
            <BookOpen class="size-4" />
          </EmptyMedia>
          <EmptyTitle>Kelas mengajar tidak ditemukan</EmptyTitle>
          <EmptyDescription>
            Penugasan mengajar tidak tersedia atau Anda tidak memiliki akses ke
            kelas ini.
          </EmptyDescription>
        </EmptyHeader>
      </Empty>

      <template v-else>
        <ServiceUnavailable
          v-if="itemsFailure.isLoadingError.value"
          subject="Daftar penilaian"
          message="Terjadi kesalahan saat mengambil daftar penilaian kelas ini."
          :retry="itemsFailure.refetch"
          :is-retrying="itemsFailure.isFetching.value"
        />

        <TabsContent
          value="beranda"
          class="mt-0"
        >
          <TeachingClassDetailTab
            :assignment="assignment"
            :summative-items="summativeItems"
            :sas-items="sasItems"
          />
        </TabsContent>

        <TabsContent
          value="bobot"
          class="mt-0"
        >
          <TeachingWeightTab :assignment="assignment" />
        </TabsContent>

        <TabsContent
          value="penilaian"
          class="mt-0"
        >
          <TeachingAssessmentTab
            :assignment="assignment"
            :summative-items="summativeItems"
            :sas-items="sasItems"
            :loading-items="loadingItems"
            @refresh="refreshItems"
          />
        </TabsContent>
      </template>
    </PageCard>
  </Tabs>
</template>
