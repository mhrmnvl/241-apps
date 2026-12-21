<script setup lang="ts">
import { toRef } from 'vue'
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
import PrintDataTable from '../components/PrintDataTable.vue'
import { buildPrintRoomColumns } from '../components/printDocumentColumns'
import PrintDocumentDialogs from '../components/PrintDocumentDialogs.vue'
import PrintErrorPanel from '../components/PrintErrorPanel.vue'
import { buildPrintEventColumns } from '../components/printEventColumns'
import PrintEventFilters from '../components/PrintEventFilters.vue'
import { usePrintDocumentView } from '../composables/usePrintDocumentView'
import PrintParticipantDocument from '../documents/PrintParticipantDocument.vue'
import type { PrintDocumentKey } from '../types'
import { formatEventDate } from '../utils/printViewHelpers'

const props = defineProps<{ doc: PrintDocumentKey }>()

const {
  canManageEvents,
  definition,
  kind,
  activeEvent,
  activeRoom,
  warnings,
  hasContent,
  filteredEvents,
  filteredRooms,
  scopes,
  printSourcePack,
  printedRooms,
  pageTitle,
  backLabel,
  loading,
  error,
  resetting,
  confirmingReset,
  printOpen,
  cakupan,
  target,
  semesterId,
  status,
  search,
  page,
  pageSize,
  goTo,
  goBack,
  openPrint,
  confirmPrint,
  reloadCurrent,
  printEvent,
  confirmReset,
  printWith,
} = usePrintDocumentView(toRef(props, 'doc'))

const eventColumns = buildPrintEventColumns({
  formatDate: formatEventDate,
  onView: (event) => goTo(event.id),
  onPrint: (event) => void printEvent(event),
})

const roomColumns = buildPrintRoomColumns({
  onOpen: (room) => goTo(activeEvent.value?.id ?? null, room.id),
  onPrint: (room) => void printWith(`room:${room.id}`),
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
            :label="backLabel"
            @click="goBack"
          />
          <CardTitle size="lg">{{ pageTitle }}</CardTitle>
        </div>
        <div
          v-if="activeEvent"
          class="flex shrink-0 items-center gap-2"
        >
          <Button
            v-if="doc === 'cards' && canManageEvents"
            variant="outline"
            :disabled="resetting || !hasContent"
            @click="confirmingReset = true"
          >
            Reset password
          </Button>
          <Button
            :disabled="loading || !hasContent"
            @click="openPrint"
          >
            <Printer class="size-4" />
            Cetak
          </Button>
        </div>
      </CardHeader>
      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <PrintErrorPanel
          v-if="error"
          :subject="definition.title"
          :error="error"
          :loading="loading"
          @retry="reloadCurrent"
        />
        <template v-else>
          <p
            v-for="warning in warnings"
            :key="warning"
            class="rounded-md border border-destructive/40 bg-destructive/5 p-3 text-destructive print:hidden"
            role="alert"
          >
            {{ warning }}
          </p>

          <PrintDataTable
            v-if="!activeEvent"
            v-model:page="page"
            v-model:page-size="pageSize"
            v-model:search="search"
            class="print:hidden"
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
            v-else-if="!activeRoom"
            v-model:page="page"
            v-model:page-size="pageSize"
            v-model:search="search"
            class="print:hidden"
            show-search
            hide-pagination
            search-label="Cari ruangan"
            :columns="roomColumns"
            :data="filteredRooms"
            :loading="loading"
            item-label="ruangan"
            :empty-message="
              search
                ? 'Tidak ada data yang cocok dengan pencarian.'
                : 'Belum ada ruangan pada periode ini.'
            "
            @row-click="goTo(activeEvent.id, $event.id)"
          />

          <PrintParticipantDocument
            v-if="printSourcePack !== null || activeRoom !== null"
            :kind="kind"
            :rooms="printedRooms"
            :table-rooms="activeRoom ? [activeRoom] : []"
            :show-table="activeRoom !== null"
            @print-one="printWith(`one:${$event}`)"
          />
        </template>
      </CardContent>
      <CardFooter plain />
    </Card>

    <PrintDocumentDialogs
      v-model:print-open="printOpen"
      v-model:confirming-reset="confirmingReset"
      v-model:cakupan="cakupan"
      v-model:target="target"
      :doc="doc"
      :title="definition.title"
      :can-manage-events="canManageEvents"
      :resetting="resetting"
      :scopes="scopes"
      @confirm-print="confirmPrint"
      @confirm-reset="confirmReset"
    />
  </div>
</template>
