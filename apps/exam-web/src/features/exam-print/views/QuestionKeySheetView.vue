<script setup lang="ts">
import { Printer } from '@lucide/vue'
import { BackButton } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import PrintDataTable from '../components/PrintDataTable.vue'
import { buildPrintEventColumns } from '../components/printEventColumns'
import PrintEventFilters from '../components/PrintEventFilters.vue'
import PrintPreviewDialog from '../components/PrintPreviewDialog.vue'
import {
  buildQuestionKeyGradeColumns,
  buildQuestionKeySubjectColumns,
} from '../components/questionKeyColumns'
import { useQuestionKeyView } from '../composables/useQuestionKeyView'
import QuestionKeySheet from '../documents/QuestionKeySheet.vue'
import { formatPrintDate, formatPrintRange } from '../format'
import { formatEventDate } from '../utils/printViewHelpers'

const {
  activeEvent,
  activeSubject,
  filteredEvents,
  filteredSubjects,
  filteredGrades,
  pageTitle,
  printTargetsList,
  semesterId,
  status,
  search,
  page,
  pageSize,
  loading,
  printing,
  previewOpen,
  preview,
  printList,
  goTo,
  printTargets,
  printEvent,
  openPreview,
} = useQuestionKeyView()

const eventColumns = buildPrintEventColumns({
  formatDate: formatEventDate,
  onView: (event) => goTo(event.id),
  onPrint: (event) => void printEvent(event.id),
})

const subjectColumns = buildQuestionKeySubjectColumns({
  onOpen: (group) => goTo(activeEvent.value?.id ?? null, group.id),
  onPrint: (group) => void printTargets(group.grades),
})

const gradeColumns = buildQuestionKeyGradeColumns({
  onPreview: (target) => void openPreview(target),
  onPrint: (target) => void printTargets([target]),
})
</script>

<template>
  <div class="print-body flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <div class="flex min-w-0 items-center gap-3">
          <BackButton
            v-if="activeEvent"
            :label="
              activeSubject
                ? 'Kembali ke daftar mata pelajaran'
                : 'Kembali ke daftar periode'
            "
            @click="goTo(activeSubject ? activeEvent.id : null)"
          />
          <CardTitle size="lg">{{ pageTitle }}</CardTitle>
        </div>
        <Button
          v-if="activeEvent"
          class="shrink-0"
          :disabled="loading || printing || printTargetsList.length === 0"
          @click="printTargets(printTargetsList)"
        >
          <Printer class="size-4" />
          {{ printing ? 'Menyiapkan…' : 'Cetak' }}
        </Button>
      </CardHeader>
      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col overflow-auto"
      >
        <PrintDataTable
          v-if="!activeEvent"
          v-model:page="page"
          v-model:page-size="pageSize"
          v-model:search="search"
          show-search
          search-label="Cari periode"
          :columns="eventColumns"
          :data="filteredEvents"
          :loading="loading"
          item-label="periode"
          :empty-message="
            search
              ? 'Tidak ada data yang cocok dengan pencarian.'
              : 'Belum ada periode ujian.'
          "
          @row-click="goTo($event.id)"
        >
          <template #filters>
            <PrintEventFilters
              v-model:semester-id="semesterId"
              v-model:status="status"
            />
          </template>
        </PrintDataTable>
        <PrintDataTable
          v-else-if="activeSubject"
          v-model:page="page"
          v-model:page-size="pageSize"
          v-model:search="search"
          show-search
          hide-pagination
          search-label="Cari tingkat"
          :columns="gradeColumns"
          :data="filteredGrades"
          :loading="loading"
          item-label="tingkat"
          :empty-message="
            search
              ? 'Tidak ada data yang cocok dengan pencarian.'
              : 'Belum ada paket soal pada periode ini.'
          "
          @row-click="openPreview($event)"
        />
        <PrintDataTable
          v-else
          v-model:page="page"
          v-model:page-size="pageSize"
          v-model:search="search"
          show-search
          hide-pagination
          search-label="Cari mata pelajaran"
          :columns="subjectColumns"
          :data="filteredSubjects"
          :loading="loading"
          item-label="mata pelajaran"
          :empty-message="
            search
              ? 'Tidak ada data yang cocok dengan pencarian.'
              : 'Belum ada paket soal pada periode ini.'
          "
          @row-click="goTo(activeEvent.id, $event.id)"
        />
      </CardContent>
      <CardFooter plain />
    </Card>

    <PrintPreviewDialog
      v-model:open="previewOpen"
      title="Pratinjau Daftar Soal dan Kunci"
      description="Naskah soal dan kunci jawaban untuk arsip."
      :print-disabled="preview === null || printing"
      @print="preview && printTargets([preview.target])"
    >
      <QuestionKeySheet
        v-if="preview"
        :subject="preview.target.subjectName"
        :grade="gradeText(preview.target.gradeName)"
        :package-title="preview.pkg.title"
        :date="formatPrintDate(preview.target.startsAt)"
        :time-range="
          formatPrintRange(preview.target.startsAt, preview.target.endsAt)
        "
        :items="preview.pkg.items"
        stacked
      />
    </PrintPreviewDialog>

    <div
      v-if="printList.length > 0"
      class="print-only"
    >
      <div class="print-stack">
        <QuestionKeySheet
          v-for="sheet in printList"
          :key="sheet.target.activityId"
          :subject="sheet.target.subjectName"
          :grade="gradeText(sheet.target.gradeName)"
          :package-title="sheet.pkg.title"
          :date="formatPrintDate(sheet.target.startsAt)"
          :time-range="
            formatPrintRange(sheet.target.startsAt, sheet.target.endsAt)
          "
          :items="sheet.pkg.items"
          stacked
        />
      </div>
    </div>
  </div>
</template>
