<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { BackButton } from '@mts241alikhlash/ui'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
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
const classroomId =
  typeof route.params.classroomId === 'string' ? route.params.classroomId : ''

const editor = useLessonEditor(classroomId)
const activeDay = ref<Day>('MONDAY')

useBreadcrumbs(() => [
  { title: 'Pembelajaran', href: '#' },
  { title: 'Jadwal Pelajaran', href: '/learning/lesson' },
  {
    title: editor.classroomInfo.value
      ? `Kelas ${editor.classroomInfo.value.code}`
      : 'Kelas',
    href: '#',
  },
])

onMounted(() => {
  void editor.fetchData()
})
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col p-4 sm:p-6">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <div class="flex items-center gap-3">
          <BackButton
            label="Kembali ke jadwal pelajaran"
            @click="void router.push('/learning/lesson')"
          />
          <div class="flex flex-col gap-0.5">
            <CardTitle size="lg">Jadwal Pelajaran</CardTitle>
            <div class="text-sm font-medium text-muted-foreground">
              <span v-if="editor.classroomInfo.value">
                Kelas {{ formatEntityName(editor.classroomInfo.value.code) }}
              </span>
              <Skeleton
                v-else
                class="h-5 w-32"
              />
            </div>
          </div>
        </div>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col gap-4 overflow-auto px-4 pt-3 pb-4"
      >
        <div
          v-if="editor.loading.value"
          class="space-y-4"
        >
          <Skeleton class="h-9 w-full max-w-md rounded-lg" />
          <div class="space-y-3 rounded-md border bg-card p-4">
            <Skeleton
              v-for="i in 5"
              :key="i"
              class="h-9 w-full"
            />
          </div>
        </div>

        <Tabs
          v-else
          v-model="activeDay"
        >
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
              :can-update="can('schedules.update')"
              :can-add="editor.canAddRow(day.value)"
              :saving="Boolean(editor.isSaving.value[day.value])"
              @update-row="
                (idx, patch) => editor.updateRow(day.value, idx, patch)
              "
              @remove-row="(idx) => editor.removeRow(day.value, idx)"
              @add-row="editor.addRow(day.value)"
              @fill-all="editor.fillAllSlots(day.value)"
              @save="void editor.saveDay(day.value)"
            />
          </TabsContent>
        </Tabs>
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
