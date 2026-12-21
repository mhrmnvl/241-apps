<script setup lang="ts">
import { ref, useId } from 'vue'
import { AlertCircle, Loader2, Send } from '@lucide/vue'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { AcademicPeriodFilter } from '@/features/lookup/semester'
import RdmAccountButton from '../components/RdmAccountButton.vue'
import RdmPushAllConfirmDialog from '../components/RdmPushAllConfirmDialog.vue'
import RdmPushDetailDialog from '../components/RdmPushDetailDialog.vue'
import { createRdmPushAllColumns } from '../components/rdmPushAllColumns'
import { useRdmPushAll } from '../composables/useRdmPushAll'
import type { RdmPushStatusRowDto } from '../types'

const id = useId()
const state = useRdmPushAll()
const confirmOpen = ref(false)
const detailOpen = ref(false)
const detailRow = ref<RdmPushStatusRowDto | null>(null)

function openDetail(row: RdmPushStatusRowDto) {
  setTimeout(() => {
    detailRow.value = row
    detailOpen.value = true
  }, 0)
}

const columns = createRdmPushAllColumns(openDetail)

async function handleConfirmPush() {
  confirmOpen.value = false
  await state.pushAll()
}
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Kirim ke RDM</CardTitle>
        <div class="flex shrink-0 items-center gap-2">
          <RdmAccountButton />
          <Button
            class="shrink-0"
            :disabled="
              !state.configured.value ||
              state.running.value ||
              state.loading.value ||
              !state.semesterId.value ||
              !state.canReadSemesters.value
            "
            @click="confirmOpen = true"
          >
            <Loader2
              v-if="state.running.value"
              class="animate-spin"
            />
            <Send v-else />
            Kirim
          </Button>
        </div>
      </CardHeader>

      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <Alert
          v-if="!state.canReadSemesters.value"
          variant="destructive"
        >
          <AlertCircle />
          <AlertDescription>
            Akun Anda belum memiliki izin baca semester (semesters.read) untuk
            memuat daftar kelas dan memulai pengiriman ke RDM.
          </AlertDescription>
        </Alert>

        <Alert
          v-if="state.error.value"
          variant="destructive"
        >
          <AlertCircle />
          <AlertDescription>{{ state.error.value }}</AlertDescription>
        </Alert>

        <DataTable
          mobile="cards"
          :columns="columns"
          :data="state.filteredRows.value"
          :is-loading="state.loading.value"
          item-label="mata pelajaran"
          hide-pagination
          :page-size="500"
          :row-clickable="() => true"
          @row-click="openDetail"
        >
          <template #filters>
            <AcademicPeriodFilter
              v-if="state.semesters.value.length > 0"
              v-model:semester-id="state.semesterId.value"
              :semesters="state.semesters.value"
            />
            <FloatingLabelField
              label="Tingkat"
              :for="`${id}-grade`"
              class="w-fit min-w-28"
              :floating="Boolean(state.selectedGrade.value)"
            >
              <Select
                v-model="state.selectedGrade.value"
                :disabled="state.gradeOptions.value.length === 0"
              >
                <SelectTrigger
                  :id="`${id}-grade`"
                  class="w-full"
                >
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem
                    v-for="grade in state.gradeOptions.value"
                    :key="grade"
                    :value="grade"
                  >
                    {{ grade }}
                  </SelectItem>
                </SelectContent>
              </Select>
            </FloatingLabelField>
            <FloatingLabelField
              label="Kelas"
              :for="`${id}-classroom`"
              class="w-fit min-w-28"
              :floating="Boolean(state.selectedClassroom.value)"
            >
              <Select
                v-model="state.selectedClassroom.value"
                :disabled="
                  !state.selectedGrade.value ||
                  state.classroomOptions.value.length === 0
                "
              >
                <SelectTrigger
                  :id="`${id}-classroom`"
                  class="w-full"
                >
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem
                    v-for="cls in state.classroomOptions.value"
                    :key="cls"
                    :value="cls"
                  >
                    {{ cls }}
                  </SelectItem>
                </SelectContent>
              </Select>
            </FloatingLabelField>
          </template>
          <template #header-right>
            <SearchInput
              v-model="state.search.value"
              class="sm:w-48"
              label="Cari mapel atau guru"
              :disabled="!state.selectedClassroom.value"
            />
          </template>
          <template #mobile-toolbar>
            <SearchInput
              v-model="state.search.value"
              class="w-full"
              label="Cari mapel atau guru"
              :disabled="!state.selectedClassroom.value"
            />
          </template>
          <template #empty>
            <DataTableEmpty
              :message="
                !state.selectedGrade.value
                  ? 'Pilih tingkat dan kelas untuk menampilkan daftar kirim ke RDM.'
                  : !state.selectedClassroom.value
                    ? 'Pilih kelas untuk menampilkan daftar kirim ke RDM.'
                    : state.search.value.trim()
                      ? 'Tidak ada data yang cocok dengan pencarian.'
                      : 'Belum ada data pengiriman RDM untuk kelas ini.'
              "
            />
          </template>
        </DataTable>
      </CardContent>
      <CardFooter plain />
    </Card>

    <RdmPushAllConfirmDialog
      v-model:open="confirmOpen"
      v-model:resend="state.resend.value"
      :running="state.running.value"
      @confirm="handleConfirmPush"
    />

    <RdmPushDetailDialog
      v-model:open="detailOpen"
      :row="detailRow"
    />
  </div>
</template>
