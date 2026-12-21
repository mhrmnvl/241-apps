<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useRoute } from 'vue-router'
import { ClipboardList, Home, Trophy } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
} from '@mts241alikhlash/ui/card'
import {
  Empty,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from '@mts241alikhlash/ui/empty'
import {
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
} from '@mts241alikhlash/ui/tabs'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import ExtracurricularDialogs from '../components/ExtracurricularDialogs.vue'
import ExtracurricularMembersDialog from '../components/ExtracurricularMembersDialog.vue'
import ExtracurricularOverviewTab from '../components/ExtracurricularOverviewTab.vue'
import ExtracurricularScoreTab from '../components/ExtracurricularScoreTab.vue'
import { useExtracurricularScores } from '../composables/useExtracurricularScores'

const route = useRoute()
const { can } = useRoleGuard()
const canManageAll = computed(() => can('extracurricular-scores.manage-all'))
const extracurricularId = computed(() =>
  String(route.params.extracurricularId ?? ''),
)
const querySemesterId = computed(() => {
  const raw = route.query.semesterId
  const value = Array.isArray(raw) ? raw[0] : raw
  return typeof value === 'string' ? value : ''
})

const activeTab = ref<'beranda' | 'penilaian'>('beranda')
const confirmOpen = ref(false)
const filterOpen = ref(false)
const membersOpen = ref(false)

watch(extracurricularId, () => {
  activeTab.value = 'beranda'
})

const {
  semesters,
  semesterId,
  selectedId,
  items,
  selected,
  members,
  dirty,
  canManage,
  canManageMembers,
  gradedCount,
  loading,
  saving,
  updateRow,
  save,
  refreshAfterMembersSaved,
} = useExtracurricularScores(extracurricularId, querySemesterId)

const activeSemester = computed(
  () => semesters.value.find((s) => s.id === semesterId.value) ?? null,
)
const semesterLabel = computed(() => {
  const raw = activeSemester.value?.type?.name?.trim()
  if (!raw) return '-'
  if (raw.toUpperCase() === 'ODD') return 'Ganjil'
  if (raw.toUpperCase() === 'EVEN') return 'Genap'
  return raw
})

async function handleConfirmSave() {
  confirmOpen.value = false
  await save()
}

useBreadcrumbs(() => [
  { title: 'Tugas Tambahan', href: '#' },
  {
    title: 'Ekstrakurikuler',
    href: canManageAll.value ? '/extracurricular' : '#',
  },
  { title: selected.value?.name ?? 'Ekstrakurikuler', href: route.path },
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
          <TabsList v-if="selected">
            <TabsTrigger value="beranda">
              <Home />
              Beranda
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
          <Empty v-if="!loading && !selected">
            <EmptyHeader>
              <EmptyMedia variant="icon">
                <Trophy class="size-4" />
              </EmptyMedia>
              <EmptyTitle>Ekstrakurikuler tidak ditemukan</EmptyTitle>
            </EmptyHeader>
          </Empty>

          <template v-else-if="selected">
            <TabsContent
              value="beranda"
              class="mt-0"
            >
              <ExtracurricularOverviewTab
                :extracurricular-name="selected.name"
                :academic-year-name="activeSemester?.academicYear?.name ?? '-'"
                :semester-name="semesterLabel"
                :members="members"
                :loading="loading"
                :can-manage-members="canManageMembers"
                @manage-members="membersOpen = true"
              />
            </TabsContent>

            <TabsContent
              value="penilaian"
              class="mt-0 flex min-h-0 flex-1 flex-col"
            >
              <ExtracurricularScoreTab
                :extracurricular-id="selectedId"
                :members="members"
                :loading="loading"
                :saving="saving"
                :dirty="dirty"
                :can-manage="canManage"
                @update-row="updateRow"
                @save="confirmOpen = true"
              />
            </TabsContent>
          </template>
        </CardContent>
        <CardFooter plain />
      </Tabs>
    </Card>

    <ExtracurricularDialogs
      v-model:filter-open="filterOpen"
      v-model:confirm-open="confirmOpen"
      v-model:semester-id="semesterId"
      v-model:selected-id="selectedId"
      :semesters="semesters"
      :items="items"
      :total-count="members.length"
      :graded-count="gradedCount"
      @confirm-save="handleConfirmSave"
    />

    <ExtracurricularMembersDialog
      v-if="selected && semesterId"
      v-model:open="membersOpen"
      :item="selected"
      :semester-id="semesterId"
      @saved="refreshAfterMembersSaved"
    />
  </div>
</template>
