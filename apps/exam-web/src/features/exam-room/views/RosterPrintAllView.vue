<script setup lang="ts">
import { useId } from 'vue'
import { FileStack, Printer } from '@lucide/vue'
import { PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from '@mts241alikhlash/ui/empty'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Spinner } from '@mts241alikhlash/ui/spinner'
import RosterSheet from '../components/RosterSheet.vue'
import { useRosterPrintAll } from '../composables/useRosterPrintAll'

const props = defineProps<{ kind: 'cards' | 'labels' }>()
const eventFieldId = useId()

const {
  events,
  eventId,
  loading,
  error,
  skippedRooms,
  title,
  hasRows,
  printableSheets,
  print,
  loadAll,
  changeEvent,
} = useRosterPrintAll(() => props.kind)
</script>

<template>
  <PageCard :title="title">
    <template #actions>
      <Button
        class="shrink-0"
        :disabled="loading || !hasRows"
        @click="print"
      >
        <Printer class="size-4" />
        Cetak A4
      </Button>
    </template>

    <div class="print-stack space-y-4">
      <div class="flex flex-wrap items-end gap-2 print:hidden">
        <FloatingLabelField
          label="Periode Ujian"
          :for="eventFieldId"
          class="w-fit min-w-44 max-w-64"
          floating
        >
          <Select
            :model-value="eventId"
            @update:model-value="changeEvent"
          >
            <SelectTrigger
              :id="eventFieldId"
              class="w-full"
            >
              <SelectValue placeholder="Pilih periode" />
            </SelectTrigger>
            <SelectContent>
              <SelectItem
                v-for="event in events"
                :key="event.id"
                :value="event.id"
              >
                {{ event.name }}
              </SelectItem>
            </SelectContent>
          </Select>
        </FloatingLabelField>
      </div>

      <ServiceUnavailable
        v-if="error"
        class="print:hidden"
        :message="error"
        :retry="() => void loadAll(eventId)"
        :is-retrying="loading"
      />

      <p
        v-else-if="loading"
        class="flex items-center gap-2 text-control text-muted-foreground"
        role="status"
      >
        <Spinner />
        Menyiapkan dokumen…
      </p>

      <Empty
        v-else-if="events.length === 0"
        class="border"
      >
        <EmptyHeader>
          <EmptyMedia variant="icon">
            <FileStack />
          </EmptyMedia>
          <EmptyTitle>Belum ada periode ujian</EmptyTitle>
          <EmptyDescription>
            Kartu peserta dibuat dari periode ujian yang sudah memiliki ruangan
            dan kursi.
          </EmptyDescription>
        </EmptyHeader>
      </Empty>

      <Empty
        v-else-if="!hasRows"
        class="border"
      >
        <EmptyHeader>
          <EmptyMedia variant="icon">
            <FileStack />
          </EmptyMedia>
          <EmptyTitle>Belum ada peserta</EmptyTitle>
          <EmptyDescription>
            {{
              skippedRooms > 0
                ? 'Tidak ada ruangan pada periode ini yang bisa Anda akses.'
                : 'Periode ini belum memiliki kursi peserta di ruangan mana pun.'
            }}
          </EmptyDescription>
        </EmptyHeader>
      </Empty>

      <template v-else>
        <Alert
          v-if="skippedRooms > 0"
          variant="destructive"
          class="print:hidden"
        >
          <AlertDescription>
            {{ skippedRooms }} ruangan dilewati karena Anda tidak bertugas di
            sana.
          </AlertDescription>
        </Alert>
        <section
          v-for="sheet in printableSheets"
          :key="sheet.roomId"
          class="print-room space-y-3"
        >
          <h2 class="text-base font-semibold">
            {{ sheet.label }}
            <span class="ml-1 text-control font-normal text-muted-foreground">
              {{ sheet.rows.length }} peserta
            </span>
          </h2>
          <RosterSheet
            :kind="kind"
            :rows="sheet.rows"
            :room-label="sheet.label"
            :room-code="sheet.roomCode"
            :short-warning="
              sheet.total > sheet.loaded
                ? `Memuat ${sheet.loaded} dari ${sheet.total} peserta.`
                : null
            "
          />
        </section>
      </template>
    </div>
  </PageCard>
</template>
