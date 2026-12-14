<script setup lang="ts">
import { Hash } from '@lucide/vue'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { AcademicPeriodFilter } from '@/features/lookup/semester'
import { participantNumberColumns } from '../components/participantNumberColumns'
import { useParticipantNumbers } from '../composables/useParticipantNumbers'

const {
  semesterId,
  loading,
  issuing,
  search,
  page,
  pageSize,
  lastIssue,
  rows,
  issuedCount,
  filteredRows,
  skippedNames,
  changePageSize,
  issue,
} = useParticipantNumbers()
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Nomor Peserta</CardTitle>
        <Button
          class="shrink-0"
          :disabled="!semesterId || issuing"
          @click="issue"
        >
          <Hash class="size-4" />
          {{ issuing ? 'Menerbitkan...' : 'Terbitkan nomor' }}
        </Button>
      </CardHeader>
      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <dl
          class="flex flex-wrap items-start justify-between gap-x-6 gap-y-2 rounded-md border bg-muted/30 px-4 py-2"
        >
          <div class="flex flex-col gap-0.5">
            <dt class="text-control text-muted-foreground">Terdaftar</dt>
            <dd class="font-medium">{{ rows.length }}</dd>
          </div>
          <div class="flex flex-col gap-0.5">
            <dt class="text-control text-muted-foreground">Sudah bernomor</dt>
            <dd class="font-medium">{{ issuedCount }}</dd>
          </div>
          <div class="flex flex-col gap-0.5">
            <dt class="text-control text-muted-foreground">Belum bernomor</dt>
            <dd
              :class="[
                'font-medium',
                rows.length - issuedCount > 0 && 'text-warning',
              ]"
            >
              {{ rows.length - issuedCount }}
            </dd>
          </div>
        </dl>
        <Alert
          v-if="lastIssue && skippedNames.length"
          variant="destructive"
        >
          <AlertTitle>
            {{ skippedNames.length }} siswa dilewati karena belum memiliki
            tingkat kelas
          </AlertTitle>
          <AlertDescription>{{ skippedNames.join(', ') }}</AlertDescription>
        </Alert>
        <DataTable
          mobile="cards"
          :columns="participantNumberColumns"
          :data="filteredRows"
          :page="page"
          :page-size="pageSize"
          :is-loading="loading"
          item-label="siswa"
          @update:page="page = $event"
          @update:page-size="changePageSize"
        >
          <template #filters>
            <AcademicPeriodFilter v-model:semester-id="semesterId" />
          </template>
          <template #header-right>
            <SearchInput
              v-model="search"
              class="sm:w-40"
              label="Cari nama atau NIS"
            />
          </template>
          <template #mobile-toolbar>
            <SearchInput
              v-model="search"
              label="Cari nama atau NIS"
              class="w-full"
            />
          </template>
          <template #empty>
            <DataTableEmpty
              :message="
                search
                  ? 'Tidak ada siswa yang cocok dengan pencarian.'
                  : 'Belum ada siswa terdaftar pada semester ini.'
              "
            />
          </template>
        </DataTable>
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
