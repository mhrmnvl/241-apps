<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { BackButton, DataTable } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { buildBuilderColumns } from '../components/builderColumns'
import ApprovedEditNotice from '../components/ApprovedEditNotice.vue'
import PackageDetailEmpty from '../components/PackageDetailEmpty.vue'
import PackageDetailHeaderActions from '../components/PackageDetailHeaderActions.vue'
import PackageDetailSummary from '../components/PackageDetailSummary.vue'
import ReturnedNotes from '../components/ReturnedNotes.vue'
import TakeQuestionsDialog from '../components/TakeQuestionsDialog.vue'
import { usePackageBuilder } from '../composables/usePackageBuilder'
import { examPackageService } from '../services/examPackageService'
import { useExamPackageStore } from '../stores/examPackageStore'
import type { ExamPackageItemView } from '../types'

const route = useRoute()
const router = useRouter()
const { hasPermission } = useAuthSession()
const store = useExamPackageStore()

const id = computed(() => String(route.params.id ?? ''))
const builder = usePackageBuilder(id)
const { pkg, loading, loadFailed, error, canEdit } = builder

const takeOpen = ref(false)

const status = computed(() => pkg.value?.status ?? null)
const canImport = computed(() => hasPermission('exam-questions.create'))
const totalPoints = computed(() =>
  (pkg.value?.items ?? []).reduce((sum, item) => sum + item.points, 0),
)

const columns = computed(() =>
  buildBuilderColumns({
    canEdit: canEdit.value,
    total: pkg.value?.items.length ?? 0,
    noteOf: builder.noteOf,
    onOpen: (item: ExamPackageItemView) =>
      void router.push(
        `/exam/packages/${id.value}/questions/${item.questionId}`,
      ),
    onMove: (item, direction) => void builder.move(item.questionId, direction),
    onRemove: async (item, { closeAlert, setLoading }) => {
      setLoading(true)
      const removed = await builder.remove(item.questionId)
      setLoading(false)
      if (removed) closeAlert()
    },
  }),
)

const backPath = computed(() =>
  pkg.value?.subjectId
    ? `/exam/packages/subjects/${pkg.value.subjectId}`
    : '/exam/packages',
)

useBreadcrumbs(() => {
  const sid = pkg.value?.subjectId
  const label = sid ? store.subjectName(sid) : '-'
  const packagesHref = hasPermission('exam-questions.manage-all')
    ? '/exam/packages'
    : '#'
  return [
    { title: 'Bank Soal', href: '#' },
    { title: 'Paket Soal', href: packagesHref },
    ...(sid && label !== '-' ? [{ title: label, href: backPath.value }] : []),
    { title: pkg.value?.title ?? 'Paket' },
  ]
})

async function reload() {
  takeOpen.value = false
  await builder.load()
}

watch(id, reload)

onMounted(async () => {
  await examPackageService.loadReferences()
  await builder.load()
})
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <div class="flex items-center gap-3">
          <BackButton
            label="Kembali ke Paket Soal"
            @click="router.push(backPath)"
          />
          <CardTitle
            size="lg"
            class="truncate"
            >{{ pkg?.title ?? 'Paket Soal' }}</CardTitle
          >
        </div>
        <PackageDetailHeaderActions
          v-if="pkg && canEdit"
          :can-import="canImport"
          @take-from-other="takeOpen = true"
          @import-file="router.push(`/exam/packages/${id}/import`)"
          @add-question="router.push(`/exam/packages/${id}/questions/new`)"
        />
      </CardHeader>

      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col gap-4 overflow-auto"
      >
        <Alert
          v-if="loadFailed"
          variant="destructive"
          class="grid-cols-1"
        >
          <AlertDescription class="flex flex-wrap items-center gap-3">
            <span>Paket tidak dapat dimuat.</span>
            <Button
              variant="outline"
              size="sm"
              @click="builder.load()"
            >
              Coba lagi
            </Button>
          </AlertDescription>
        </Alert>
        <p
          v-else-if="!loading && !pkg"
          class="text-control"
          role="status"
        >
          Paket tidak ditemukan.
        </p>
        <template v-if="pkg">
          <Alert
            v-if="error"
            variant="destructive"
            class="shrink-0 grid-cols-1"
          >
            <AlertDescription>{{ error }}</AlertDescription>
          </Alert>
          <ApprovedEditNotice v-if="status === 'APPROVED' && canEdit" />
          <ReturnedNotes :review="builder.lastReturn.value" />
          <PackageDetailSummary
            class="shrink-0"
            :pkg="pkg"
            :subject-name="store.subjectName(pkg.subjectId)"
            :grade-name="store.gradeName(pkg.gradeId)"
            :total-points="totalPoints"
          />
          <Card
            gap="none"
            class="shrink-0"
          >
            <CardHeader standard>
              <CardTitle size="md">Daftar Soal</CardTitle>
            </CardHeader>
            <CardContent variant="standard">
              <DataTable
                mobile="cards"
                hide-pagination
                :columns="columns"
                :data="pkg.items"
                :page="1"
                :page-size="Math.max(pkg.items.length, 1)"
                :total-items="pkg.items.length"
                item-label="soal"
              >
                <template #empty>
                  <PackageDetailEmpty
                    :can-edit="canEdit"
                    :can-import="canImport"
                    @create-first="
                      router.push(`/exam/packages/${id}/questions/new`)
                    "
                    @import-file="router.push(`/exam/packages/${id}/import`)"
                    @take-from-other="takeOpen = true"
                  />
                </template>
              </DataTable>
            </CardContent>
          </Card>
        </template>
      </CardContent>
      <CardFooter plain />
    </Card>

    <TakeQuestionsDialog
      v-if="takeOpen && pkg"
      v-model:open="takeOpen"
      :package-id="pkg.id"
      :subject-id="pkg.subjectId"
      :grade-id="pkg.gradeId"
      @taken="builder.load()"
    />
  </div>
</template>
