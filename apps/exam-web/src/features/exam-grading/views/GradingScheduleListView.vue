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
import AdjustKeyDialog from '@/features/exam-package/components/AdjustKeyDialog.vue'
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
const adjustKeyTarget = ref<{ packageId: string; title: string } | null>(null)
const canAdjustKey = computed(
  () =>
    hasPermission('exam-packages.adjust-key') &&
    hasPermission('exam-packages.read'),
)
const openAdjustKey = (packageId: string, title: string) => {
  adjustKeyTarget.value = { packageId, title }
}
const tree = useGradingScheduleTree()

const pinnedRight = { right: ['progress', 'actions'] }
const periodColumns = computed(() =>
  buildPeriodColumns({
    schedulesOf: tree.byEvent.schedulesOf,
    onOpen: (row) => tree.goTo(row.id),
  }),
)
const subjectColumns = computed(() =>
  buildSubjectColumns((row) => tree.goTo(tree.eventParam.value, row.id)),
)
const gradeColumns = computed(() =>
  buildGradeColumns(
    (row) => tree.goTo(tree.eventParam.value, tree.subjectParam.value, row.id),
    {
      canAdjustKey: canAdjustKey.value,
      onAdjustKey: (row, packageId) =>
        openAdjustKey(packageId, `${tree.pageTitle.value} · ${row.grade}`),
    },
  ),
)
const classColumns = computed(() =>
  buildClassColumns({
    subjectName: tree.subjectName,
    canParticipants: canReadMakeup(hasPermission),
    onParticipants: (schedule) => (participantsTarget.value = schedule),
    canAdjustKey: canAdjustKey.value,
    onAdjustKey: (schedule) =>
      schedule.packageId &&
      openAdjustKey(
        schedule.packageId,
        `${tree.subjectName(schedule)} · ${schedule.classroomName ?? '-'}`,
      ),
    onOpen: tree.openGradingSchedule,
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
            v-if="
              tree.level.value === 'subject' ||
              tree.level.value === 'grade' ||
              tree.level.value === 'class'
            "
            :label="tree.backLabel.value"
            @click="tree.goBack"
          />
          <CardTitle size="lg">{{ tree.pageTitle.value }}</CardTitle>
        </div>
      </CardHeader>
      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <div
          v-if="tree.listError.value"
          class="space-y-3 rounded-md border p-4"
          role="alert"
        >
          <p class="text-control">
            {{ tree.listError.value }}
          </p>
          <Button
            variant="outline"
            @click="tree.refresh()"
          >
            Coba lagi
          </Button>
        </div>
        <GradingScheduleDataTable
          v-else-if="tree.level.value === 'period'"
          :columns="periodColumns"
          :data="tree.periodRows.value"
          :page="tree.page.value"
          :page-size="tree.pageSize.value"
          :pinned-columns="pinnedRight"
          :loading="tree.loading.value"
          item-label="periode"
          :semester-id="tree.semesterId.value"
          @row-click="tree.goTo($event.id)"
          @update:page="tree.page.value = $event"
          @update:page-size="tree.pageSize.value = $event"
        />
        <GradingScheduleDataTable
          v-else-if="tree.level.value === 'subject'"
          :columns="subjectColumns"
          :data="tree.subjectNodes.value"
          :page="tree.page.value"
          :page-size="tree.pageSize.value"
          :pinned-columns="pinnedRight"
          :loading="tree.loading.value"
          item-label="mapel"
          :semester-id="tree.semesterId.value"
          @row-click="tree.goTo(tree.eventParam.value, $event.id)"
          @update:page="tree.page.value = $event"
          @update:page-size="tree.pageSize.value = $event"
        />
        <GradingScheduleDataTable
          v-else-if="tree.level.value === 'grade'"
          :columns="gradeColumns"
          :data="tree.gradeNodes.value"
          :page="tree.page.value"
          :page-size="tree.pageSize.value"
          :pinned-columns="pinnedRight"
          :loading="tree.loading.value"
          item-label="tingkat"
          :semester-id="tree.semesterId.value"
          @row-click="
            tree.goTo(tree.eventParam.value, tree.subjectParam.value, $event.id)
          "
          @update:page="tree.page.value = $event"
          @update:page-size="tree.pageSize.value = $event"
        />
        <GradingScheduleDataTable
          v-else-if="tree.level.value === 'class'"
          :columns="classColumns"
          :data="tree.classRows.value"
          :page="tree.page.value"
          :page-size="tree.pageSize.value"
          :pinned-columns="pinnedRight"
          :loading="tree.loading.value"
          item-label="kelas"
          :semester-id="tree.semesterId.value"
          @row-click="tree.openGradingSchedule"
          @update:page="tree.page.value = $event"
          @update:page-size="tree.pageSize.value = $event"
        />
        <GradingScheduleDataTable
          v-else
          :columns="classColumns"
          :data="tree.paged.schedules.value"
          :page="tree.page.value"
          :page-size="tree.pageSize.value"
          :total-items="tree.paged.totalItems.value"
          :loading="tree.loading.value"
          item-label="ujian"
          :show-semester-filter="!tree.isExam.value"
          :semester-id="tree.semesterId.value"
          @row-click="tree.openGradingSchedule"
          @update:page="tree.page.value = $event"
          @update:page-size="tree.pageSize.value = $event"
          @update:semester-id="tree.semesterId.value = $event"
        />
      </CardContent>
      <CardFooter plain />
    </Card>

    <MakeupParticipantsDialog
      v-if="participantsTarget"
      :open="true"
      :schedule-id="participantsTarget.id"
      :type="participantsTarget.type"
      :title="`${tree.subjectName(participantsTarget)} · ${participantsTarget.classroomName ?? '-'}`"
      @update:open="(value: boolean) => !value && (participantsTarget = null)"
    />

    <AdjustKeyDialog
      v-if="adjustKeyTarget"
      :open="true"
      :package-id="adjustKeyTarget.packageId"
      :title="adjustKeyTarget.title"
      @update:open="(value: boolean) => !value && (adjustKeyTarget = null)"
      @adjusted="tree.refresh()"
    />
  </div>
</template>
