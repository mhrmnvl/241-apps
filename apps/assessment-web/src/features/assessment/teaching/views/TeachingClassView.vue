<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref } from 'vue'
import { useRoute } from 'vue-router'
import { AlertCircle, BookOpen, ClipboardList, Home, Scale } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
} from '@mts241alikhlash/ui/card'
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
  sumatifItems,
  sasItems,
  loadingAssignment,
  loadingItems,
  itemsError,
  refreshItems,
} = useTeachingClass(teachingAssignmentId)

const itemsErrorMessage = computed(() =>
  itemsError.value
    ? readServiceError(itemsError.value, 'Gagal memuat daftar penilaian.')
    : null,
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
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <Tabs
        v-model="activeTab"
        class="flex min-h-0 flex-1 flex-col"
      >
        <CardHeader standard>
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
        </CardHeader>

        <CardContent
          variant="standard"
          class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
        >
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

          <Empty v-else-if="!assignment">
            <EmptyHeader>
              <EmptyMedia variant="icon">
                <BookOpen class="size-4" />
              </EmptyMedia>
              <EmptyTitle>Kelas mengajar tidak ditemukan</EmptyTitle>
              <EmptyDescription>
                Penugasan mengajar tidak tersedia atau Anda tidak memiliki akses
                ke kelas ini.
              </EmptyDescription>
            </EmptyHeader>
          </Empty>

          <template v-else>
            <Alert
              v-if="itemsErrorMessage"
              variant="destructive"
            >
              <AlertCircle class="size-4" />
              <AlertDescription>{{ itemsErrorMessage }}</AlertDescription>
            </Alert>

            <TabsContent
              value="beranda"
              class="mt-0"
            >
              <TeachingClassDetailTab
                :assignment="assignment"
                :sumatif-items="sumatifItems"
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
              class="mt-0 flex min-h-0 flex-1 flex-col"
            >
              <TeachingAssessmentTab
                :assignment="assignment"
                :sumatif-items="sumatifItems"
                :sas-items="sasItems"
                :loading-items="loadingItems"
                @refresh="refreshItems"
              />
            </TabsContent>
          </template>
        </CardContent>
        <CardFooter plain />
      </Tabs>
    </Card>
  </div>
</template>
