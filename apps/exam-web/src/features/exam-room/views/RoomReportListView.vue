<script setup lang="ts">
import { Printer } from '@lucide/vue'
import { BackButton, ServiceUnavailable } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { isOutageMessage } from '@mts241alikhlash/web-shared/utils/service-error'
import RoomReportListDialogs from '../components/RoomReportListDialogs.vue'
import RoomReportListTable from '../components/RoomReportListTable.vue'
import { useRoomReportList } from '../composables/useRoomReportList'

const {
  reports,
  events,
  eventId,
  activeEventName,
  filterOpen,
  search,
  loading,
  error,
  page,
  pageSize,
  orderedDays,
  activeDay,
  activeSubject,
  level,
  backLabel,
  pageTitle,
  goTo,
  goBack,
  loadReports,
  changeEvent,
  dayColumns,
  subjectColumns,
  roomColumns,
  submission,
  printState,
  replaceTarget,
  replaceBusy,
  replaceError,
  replaceFile,
} = useRoomReportList()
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
            v-if="activeDay"
            :label="backLabel"
            @click="goBack"
          />
          <CardTitle size="lg">
            {{ pageTitle }}
          </CardTitle>
        </div>
        <Button
          class="shrink-0"
          :disabled="loading || reports.length === 0"
          @click="printState.openPrint()"
        >
          <Printer class="size-4" />
          Cetak
        </Button>
      </CardHeader>
      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col overflow-auto"
      >
        <ServiceUnavailable
          v-if="error && isOutageMessage(error)"
          class="mx-4"
          subject="Berita acara"
          :message="error"
          :retry="loadReports"
          :is-retrying="loading"
        />
        <div
          v-else-if="error"
          class="m-4 space-y-3 rounded-md border p-4"
          role="alert"
        >
          <p class="text-control">{{ error }}</p>
          <Button
            variant="outline"
            @click="loadReports"
          >
            Coba lagi
          </Button>
        </div>
        <RoomReportListTable
          v-else
          v-model:search="search"
          v-model:page="page"
          v-model:page-size="pageSize"
          :level="level"
          :day-columns="dayColumns"
          :subject-columns="subjectColumns"
          :room-columns="roomColumns"
          :days="orderedDays"
          :subjects="activeDay?.subjects ?? []"
          :rooms="activeSubject?.rooms ?? []"
          :events="events"
          :event-id="eventId"
          :active-event-name="activeEventName"
          :loading="loading"
          @open-day="(row) => goTo(row.id)"
          @open-subject="(row) => goTo(row.dayKey, row.id)"
          @open-room="(row) => void printState.openPreview(row)"
          @change-event="changeEvent"
          @open-filter="filterOpen = true"
        />
      </CardContent>
      <CardFooter plain />
    </Card>

    <RoomReportListDialogs
      v-model:filter-open="filterOpen"
      v-model:preview-open="printState.previewOpen.value"
      v-model:print-open="printState.printOpen.value"
      v-model:print-scope="printState.printScope.value"
      v-model:print-day-id="printState.printDayId.value"
      v-model:print-subject-id="printState.printSubjectId.value"
      v-model:print-room-id="printState.printRoomId.value"
      v-model:replace-target="replaceTarget"
      :events="events"
      :event-id="eventId"
      :preview-loading="printState.previewLoading.value"
      :preview-doc="printState.previewDoc.value"
      :day-choices="printState.dayChoices.value"
      :subject-choices="printState.subjectChoices.value"
      :room-choices="printState.roomChoices.value"
      :can-print="printState.canPrint.value"
      :print-loading="printState.printLoading.value"
      :print-error="printState.printError.value"
      :print-docs="printState.printDocs.value"
      :submission="submission"
      :replace-busy="replaceBusy"
      :replace-error="replaceError"
      @change-event="changeEvent"
      @print-preview="printState.printPreview()"
      @confirm-print="printState.confirmPrint()"
      @replace-file="replaceFile"
    />
  </div>
</template>
