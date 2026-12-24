<script setup lang="ts">
import { computed, ref } from 'vue'
import { Filter, Loader2, Save, Users } from '@lucide/vue'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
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
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { usePredicateWords } from '@/features/assessment/rapor-format'
import { AcademicPeriodFilter } from '@/features/lookup/semester'
import ExtracurricularDialogs from '../components/ExtracurricularDialogs.vue'
import ExtracurricularMembersDialog from '../components/ExtracurricularMembersDialog.vue'
import { createExtracurricularColumns } from '../components/extracurricularColumns'
import { useExtracurricularScores } from '../composables/useExtracurricularScores'

const confirmOpen = ref(false)
const filterOpen = ref(false)
const membersOpen = ref(false)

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
} = useExtracurricularScores()

const { predicateOptions } = usePredicateWords()

const memberColumns = computed(() =>
  createExtracurricularColumns({
    canManage: () => canManage.value,
    predicateOptions: () => predicateOptions.value,
    onUpdate: updateRow,
  }),
)

const emptyMessage = computed(() => {
  if (!items.value.length) {
    return 'Belum ada ekstrakurikuler. Ekstrakurikuler diatur di aplikasi Akademik.'
  }
  if (!selectedId.value) {
    return 'Pilih ekstrakurikuler untuk menampilkan anggotanya.'
  }
  return canManageMembers.value
    ? 'Belum ada anggota. Tekan Kelola Anggota untuk menambahkan siswa.'
    : 'Belum ada anggota.'
})

async function handleConfirmSave() {
  confirmOpen.value = false
  await save()
}

useBreadcrumbs(() => [
  { title: 'Ekstrakurikuler', href: '#' },
  { title: 'Nilai Ekstrakurikuler', href: '#' },
  ...(selected.value ? [{ title: selected.value.name, href: '#' }] : []),
])
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Nilai Ekstrakurikuler</CardTitle>
        <Button
          v-if="canManageMembers"
          variant="outline"
          class="shrink-0"
          :disabled="saving"
          @click="membersOpen = true"
        >
          <Users />
          Kelola Anggota
        </Button>
      </CardHeader>

      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col overflow-auto"
      >
        <DataTable
          mobile="cards"
          :columns="memberColumns"
          :data="members"
          :is-loading="loading"
          item-label="anggota"
          hide-pagination
        >
          <template #filters>
            <AcademicPeriodFilter
              v-model:semester-id="semesterId"
              :semesters="semesters"
            />
            <FloatingLabelField
              label="Ekstrakurikuler"
              for="ekskul-select"
              class="w-fit min-w-44 max-w-64"
              :floating="Boolean(selectedId)"
            >
              <Select v-model="selectedId">
                <SelectTrigger
                  id="ekskul-select"
                  class="w-full"
                >
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem
                    v-for="item in items"
                    :key="item.id"
                    :value="item.id"
                  >
                    {{ item.name }}
                  </SelectItem>
                </SelectContent>
              </Select>
            </FloatingLabelField>
          </template>
          <template #mobile-filter>
            <Button
              variant="outline"
              class="shrink-0"
              @click="filterOpen = true"
            >
              <Filter />
              Filter
            </Button>
          </template>
          <template #empty>
            <DataTableEmpty :message="emptyMessage" />
          </template>
        </DataTable>
      </CardContent>

      <CardFooter
        v-if="selectedId && canManage"
        class="justify-end"
      >
        <Button
          :disabled="!dirty || saving"
          @click="confirmOpen = true"
        >
          <Loader2
            v-if="saving"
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

    <ExtracurricularDialogs
      v-model:filter-open="filterOpen"
      v-model:confirm-open="confirmOpen"
      v-model:semester-id="semesterId"
      v-model:selected-id="selectedId"
      :semesters="semesters"
      :items="items"
      :graded-count="gradedCount"
      :total-count="members.length"
      @confirm-save="handleConfirmSave"
    />

    <ExtracurricularMembersDialog
      v-model:open="membersOpen"
      :item="selected"
      :semester-id="semesterId"
      @saved="refreshAfterMembersSaved"
    />
  </div>
</template>
