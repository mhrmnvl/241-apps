<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { Loader2, Plus, Save, Send } from '@lucide/vue'
import { BackButton } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import { ClassroomScopeFilterDialog } from '@/features/lookup/classroom'
import CocurricularActivityDialog from '../components/CocurricularActivityDialog.vue'
import CocurricularActivityTable from '../components/CocurricularActivityTable.vue'
import CocurricularScoreTable from '../components/CocurricularScoreTable.vue'
import { useCocurricular } from '../composables/useCocurricular'
import type { CocurricularActivityValues } from '../schemas/cocurricularActivitySchema'
import type { CocurricularActivity } from '../types'

const BASE = '/cocurricular'
const route = useRoute()
const router = useRouter()
const isClassroomRoute = computed(() => Boolean(route.params?.classroomId))
const currentPath = computed(() => route.path || BASE)

const filterOpen = ref(false)
const search = ref('')
const formOpen = ref(false)
const editing = ref<CocurricularActivity | null>(null)
const cc = useCocurricular()

function openForm(activity?: CocurricularActivity) {
  editing.value = activity ?? null
  formOpen.value = true
}

async function handleSaveForm(values: CocurricularActivityValues) {
  await cc.saveActivity(editing.value, values)
  formOpen.value = false
}

function openScoring(activity: CocurricularActivity) {
  search.value = ''
  void router.push({
    path: currentPath.value,
    query: { activity: activity.id },
  })
}

function goBack() {
  search.value = ''
  void router.push({ path: currentPath.value })
}

const selectedClassroom = computed(
  () =>
    cc.classroomOptions.value.find((c) => c.id === cc.classroomId.value) ??
    null,
)

useBreadcrumbs(() => {
  const cls = selectedClassroom.value
  const open = cc.openActivity.value
  if (isClassroomRoute.value) {
    return [
      { title: 'Tugas Tambahan', href: '#' },
      { title: 'Kokurikuler', href: '#' },
      ...(cls
        ? [
            { title: `Tingkat ${gradeText(cls.grade?.name)}`, href: '#' },
            { title: `Kelas ${cls.code}`, href: currentPath.value },
          ]
        : []),
      ...(open ? [{ title: open.dimension }] : []),
    ]
  }
  return [
    { title: 'Tugas Tambahan', href: '#' },
    { title: 'Kokurikuler', href: BASE },
    ...(open && cls
      ? [
          { title: `Tingkat ${gradeText(cls.grade?.name)}`, href: BASE },
          { title: `Kelas ${cls.code}`, href: BASE },
        ]
      : []),
    ...(open ? [{ title: open.dimension }] : []),
  ]
})
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <div class="flex min-w-0 flex-1 items-center gap-3">
          <BackButton
            v-if="cc.openActivity.value"
            label="Kembali ke daftar kegiatan"
            @click="goBack"
          />
          <CardTitle size="lg">
            {{
              cc.openActivity.value
                ? cc.openActivity.value.dimension
                : 'Kokurikuler'
            }}
          </CardTitle>
        </div>
        <div
          v-if="
            !cc.openActivity.value && cc.classroomId.value && cc.canManage.value
          "
          class="flex shrink-0 items-center gap-2"
        >
          <Button
            variant="outline"
            :disabled="cc.activities.value.length === 0 || cc.submitting.value"
            @click="cc.submitAll"
          >
            <Loader2
              v-if="cc.submitting.value"
              class="animate-spin"
            />
            <Send v-else />
            Kirim
          </Button>
          <Button @click="openForm()">
            <Plus />
            Tambah
          </Button>
        </div>
      </CardHeader>

      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col overflow-auto"
      >
        <CocurricularScoreTable
          v-if="cc.openActivity.value"
          v-model:search="search"
          :students="cc.allStudents.value"
          :loading="cc.loading.value"
          :can-manage="cc.canManage.value"
          :activity-id="cc.openActivityId.value"
          :level-of="cc.levelOf"
          @set-level="cc.setLevel"
        />

        <CocurricularActivityTable
          v-else
          v-model:search="search"
          v-model:semester-id="cc.selectedSemesterId.value"
          v-model:grade-id="cc.selectedGradeId.value"
          v-model:classroom-id-model="cc.selectedClassroomId.value"
          :activities="cc.activities.value"
          :total-students="cc.allStudents.value.length"
          :loading="cc.loading.value"
          :can-manage="cc.canManage.value"
          :classroom-id="cc.classroomId.value"
          :hide-filters="isClassroomRoute"
          :semesters="cc.semesters.value"
          :grade-options="cc.gradeOptions.value"
          :classroom-options="cc.classroomOptions.value"
          :scored-count="cc.scoredCount"
          :on-delete="cc.deleteActivity"
          @open-scoring="openScoring"
          @edit="openForm"
          @send="cc.submitActivity"
          @open-filter="filterOpen = true"
        />
      </CardContent>

      <CardFooter
        v-if="cc.openActivity.value && cc.canManage.value"
        class="justify-end"
      >
        <Button
          :disabled="!cc.dirty.value || cc.saving.value"
          @click="cc.saveScores"
        >
          <Loader2
            v-if="cc.saving.value"
            class="animate-spin"
          />
          <Save v-else />
          Simpan
        </Button>
      </CardFooter>
      <CardFooter
        v-else
        plain
      />
    </Card>

    <ClassroomScopeFilterDialog
      v-model:open="filterOpen"
      v-model:semester-id="cc.selectedSemesterId.value"
      v-model:grade-id="cc.selectedGradeId.value"
      v-model:classroom-id="cc.selectedClassroomId.value"
      :semesters="cc.semesters.value"
      :grade-options="cc.gradeOptions.value"
      :classrooms="cc.classroomOptions.value"
      without-all
    />

    <CocurricularActivityDialog
      v-model:open="formOpen"
      :activity="editing"
      :dimensions="cc.dimensions.value"
      :saving="cc.saving.value"
      @submit="handleSaveForm"
    />
  </div>
</template>
