<script setup lang="ts">
import { computed, ref } from 'vue'
import { BackButton } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { canReadMakeup } from '@/features/exam-shared/makeupAccess'
import MakeupParticipantsDialog from '@/features/exam-schedule/components/MakeupParticipantsDialog.vue'
import type { GradingSchedule } from '../types'
import {
  buildClassColumns,
  buildGradeColumns,
  buildPeriodColumns,
  buildSubjectColumns,
} from '../components/gradingTreeColumns'
import GradingScheduleDataTable from '../components/GradingScheduleDataTable.vue'
import { useGradingScheduleTree } from '../composables/useGradingScheduleTree'

const { hasPermission } = useAuthSession()
const participantsTarget = ref<GradingSchedule | null>(null)
const tree = useGradingScheduleTree()
const {
  isExam,
  semesterId,
  page,
  pageSize,
  loading,
  listError,
  refresh,
  level,
  eventParam,
  subjectParam,
  byEvent,
  paged,
  periodRows,
  subjectNodes,
  gradeNodes,
  classRows,
  pageTitle,
  backLabel,
  subjectName,
  goTo,
  goBack,
  openGradingSchedule,
} = tree

const pinnedRight = { right: ['progress', 'actions'] }

const periodColumns = computed(() =>
  buildPeriodColumns({
    schedulesOf: byEvent.schedulesOf,
    onOpen: (row) => goTo(row.id),
  }),
)

const subjectColumns = computed(() =>
  buildSubjectColumns((row) => goTo(eventParam.value, row.id)),
)

const gradeColumns = computed(() =>
  buildGradeColumns((row) =>
    goTo(eventParam.value, subjectParam.value, row.id),
  ),
)

const classColumns = computed(() =>
  buildClassColumns({
    subjectName,
    canParticipants: canReadMakeup(hasPermission),
    onParticipants: (schedule) => {
      participantsTarget.value = schedule
    },
    onOpen: openGradingSchedule,
  }),
)
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <div class="flex min-w-0 items-center gap-3">
          <BackButton
            v-if="level === 'subject' || level === 'grade' || level === 'class'"
            :label="backLabel"
            @click="goBack"
          />
          <CardTitle size="lg">{{ pageTitle }}</CardTitle>
        </div>
      </CardHeader>
      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <div
          v-if="listError"
          class="space-y-3 rounded-md border p-4"
          role="alert"
        >
          <p class="text-control">
            {{ listError }}
          </p>
          <Button
            variant="outline"
            @click="refresh()"
          >
            Coba lagi
          </Button>
        </div>
        <GradingScheduleDataTable
          v-else-if="level === 'period'"
          :columns="periodColumns"
          :data="periodRows"
          :page="page"
          :page-size="pageSize"
          :pinned-columns="pinnedRight"
          :loading="loading"
          item-label="periode"
          :semester-id="semesterId"
          @row-click="goTo($event.id)"
          @update:page="page = $event"
          @update:page-size="pageSize = $event"
        />
        <GradingScheduleDataTable
          v-else-if="level === 'subject'"
          :columns="subjectColumns"
          :data="subjectNodes"
          :page="page"
          :page-size="pageSize"
          :pinned-columns="pinnedRight"
          :loading="loading"
          item-label="mapel"
          :semester-id="semesterId"
          @row-click="goTo(eventParam, $event.id)"
          @update:page="page = $event"
          @update:page-size="pageSize = $event"
        />
        <GradingScheduleDataTable
          v-else-if="level === 'grade'"
          :columns="gradeColumns"
          :data="gradeNodes"
          :page="page"
          :page-size="pageSize"
          :pinned-columns="pinnedRight"
          :loading="loading"
          item-label="tingkat"
          :semester-id="semesterId"
          @row-click="goTo(eventParam, subjectParam, $event.id)"
          @update:page="page = $event"
          @update:page-size="pageSize = $event"
        />
        <GradingScheduleDataTable
          v-else-if="level === 'class'"
          :columns="classColumns"
          :data="classRows"
          :page="page"
          :page-size="pageSize"
          :pinned-columns="pinnedRight"
          :loading="loading"
          item-label="kelas"
          :semester-id="semesterId"
          @row-click="openGradingSchedule"
          @update:page="page = $event"
          @update:page-size="pageSize = $event"
        />
        <GradingScheduleDataTable
          v-else
          :columns="classColumns"
          :data="paged.schedules.value"
          :page="page"
          :page-size="pageSize"
          :total-items="paged.totalItems.value"
          :loading="loading"
          item-label="ujian"
          :show-semester-filter="!isExam"
          :semester-id="semesterId"
          @row-click="openGradingSchedule"
          @update:page="page = $event"
          @update:page-size="pageSize = $event"
          @update:semester-id="semesterId = $event"
        />
      </CardContent>
      <CardFooter plain />
    </Card>

    <MakeupParticipantsDialog
      v-if="participantsTarget"
      :open="true"
      :schedule-id="participantsTarget.id"
      :type="participantsTarget.type"
      :title="`${subjectName(participantsTarget)} · ${participantsTarget.classroomName ?? '-'}`"
      @update:open="(value: boolean) => !value && (participantsTarget = null)"
    />
  </div>
</template>
