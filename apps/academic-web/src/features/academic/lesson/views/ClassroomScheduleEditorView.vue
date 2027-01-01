<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { UnsavedChangesDialog } from '@mts241alikhlash/platform/layout'
import { PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import {
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
} from '@mts241alikhlash/ui/tabs'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { formatEntityName } from '@mts241alikhlash/web-shared/utils/utils'
import type { Day } from '@/features/academic/time-slot'
import LessonDayEditorTable from '../components/LessonDayEditorTable.vue'
import { useLessonEditor } from '../composables/useLessonEditor'

const route = useRoute()
const router = useRouter()
const { can } = useRoleGuard()
const classroomId = computed(() =>
  typeof route.params.classroomId === 'string' ? route.params.classroomId : '',
)
const editor = useLessonEditor(classroomId)
const { semester, semesterId, query } = editor.period
const list = computed(
  () =>
    router.resolve({
      path: '/learning/lesson',
      query: { semesterId: semesterId.value },
    }).fullPath,
)
const activeDay = ref<Day>('MONDAY')

useBreadcrumbs(() => [
  { title: 'Pembelajaran', href: '#' },
  { title: 'Jadwal Pelajaran', href: list.value },
  {
    title: editor.classroomInfo.value
      ? `Kelas ${editor.classroomInfo.value.code}`
      : 'Kelas',
    href: '#',
  },
])
</script>

<template>
  <PageCard
    :title="
      editor.classroomInfo.value
        ? `Jadwal Pelajaran ${formatEntityName(editor.classroomInfo.value.code)}`
        : 'Jadwal Pelajaran'
    "
    back-label="Kembali ke jadwal pelajaran"
    :subtitle="
      semester && !semester.isActive
        ? `${semester.type.name} ${semester.academicYear.name}`
        : undefined
    "
    @back="void router.push(list)"
  >
    <ServiceUnavailable
      v-if="query.isError.value"
      subject="Semester"
      message="Daftar semester belum bisa dimuat."
      :retry="() => void query.refetch()"
    />
    <div
      v-else-if="editor.loading.value"
      class="space-y-4"
    >
      <Skeleton class="h-9 w-full max-w-md" />
      <div class="space-y-3 rounded-md border bg-card p-4">
        <Skeleton
          v-for="i in 5"
          :key="i"
          class="h-9 w-full"
        />
      </div>
    </div>

    <ServiceUnavailable
      v-else-if="editor.loadFailed.value"
      subject="Jadwal kelas"
      message="Terjadi kesalahan saat mengambil jadwal kelas ini."
      :retry="() => void editor.fetchData()"
    />

    <Tabs
      v-else
      v-model="activeDay"
    >
      <p
        v-if="editor.canEdit.value && can('teaching-assignments.read')"
        class="mb-3 text-sm"
      >
        Mata pelajaran belum ada? Tetapkan guru di
        <RouterLink
          class="underline"
          :to="{ path: '/learning/teaching-assignment', query: { semesterId } }"
          >Penugasan Mengajar</RouterLink
        >.
      </p>
      <TabsList class="mb-4 grid w-full grid-cols-3 sm:grid-cols-6">
        <TabsTrigger
          v-for="day in editor.days"
          :key="day.value"
          :value="day.value"
        >
          {{ day.label }}
        </TabsTrigger>
      </TabsList>

      <TabsContent
        v-for="day in editor.days"
        :key="day.value"
        :value="day.value"
        class="mt-0 outline-none"
      >
        <LessonDayEditorTable
          :day-label="day.label"
          :table-rows="editor.buildTableRows(day.value)"
          :editable-rows="editor.schedule.value[day.value]"
          :available-slots="editor.getAvailableLessonSlotsForDay(day.value)"
          :subjects="editor.subjects.value"
          :can-update="
            editor.canEdit.value &&
            can('schedules.update') &&
            can('teaching-assignments.read') &&
            can('schedules.read')
          "
          :can-add="editor.canAddRow(day.value)"
          :saving="Boolean(editor.isSaving.value[day.value])"
          @update-row="(idx, patch) => editor.updateRow(day.value, idx, patch)"
          @remove-row="(idx) => editor.removeRow(day.value, idx)"
          @add-row="editor.addRow(day.value)"
          @fill-all="editor.fillAllSlots(day.value)"
          @save="void editor.saveDay(day.value)"
        />
      </TabsContent>
    </Tabs>
    <template #dialogs>
      <UnsavedChangesDialog :has-changes="editor.hasChanges.value" />
    </template>
  </PageCard>
</template>
