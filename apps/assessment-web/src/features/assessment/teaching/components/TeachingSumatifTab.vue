<script setup lang="ts">
import { toRef } from 'vue'
import { FileSpreadsheet, Plus } from '@lucide/vue'
import {
  BackButton,
  DataTable,
  DataTableEmpty,
  SearchInput,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import type { AssessmentItem } from '@/features/assessment/assessment-item'
import { ScoreExchangeDialog } from '@/features/assessment/rdm'
import { useTeachingSumatif } from '../composables/useTeachingSumatif'
import TeachingItemDialog from './TeachingItemDialog.vue'
import TeachingScorePanel from './TeachingScorePanel.vue'

const props = defineProps<{
  teachingAssignmentId: string
  items: AssessmentItem[]
  loading: boolean
  defaultKktp?: number | null
  showBack?: boolean
}>()

const emit = defineEmits<{ refresh: []; back: [] }>()

const state = useTeachingSumatif(
  toRef(props, 'teachingAssignmentId'),
  toRef(props, 'items'),
  () => emit('refresh'),
)
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col space-y-4">
    <Card
      v-if="state.selectedItem.value"
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <div class="flex min-w-0 items-center gap-3">
          <BackButton
            label="Kembali ke Daftar Tugas"
            @click="state.selectedItemId.value = null"
          />
          <CardTitle size="md">{{ state.selectedItem.value.name }}</CardTitle>
        </div>
      </CardHeader>

      <TeachingScorePanel
        :assessment-item-id="state.selectedItem.value.id"
        @saved="emit('refresh')"
      />
    </Card>

    <Card
      v-else
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <div class="flex min-w-0 items-center gap-3">
          <BackButton
            v-if="showBack"
            label="Kembali ke Penilaian"
            @click="emit('back')"
          />
          <CardTitle size="md">Daftar Tugas Sumatif</CardTitle>
        </div>
        <div
          v-if="state.canExchange.value || state.canCreate.value"
          class="flex shrink-0 items-center gap-2"
        >
          <Button
            v-if="state.canExchange.value"
            variant="outline"
            @click="state.exchangeOpen.value = true"
          >
            <FileSpreadsheet />
            Impor / Ekspor
          </Button>
          <Button
            v-if="state.canCreate.value"
            @click="state.openCreate"
          >
            <Plus />
            Tambah
          </Button>
        </div>
      </CardHeader>

      <CardContent
        variant="standard"
        class="min-h-0 flex-1 overflow-auto"
      >
        <DataTable
          mobile="cards"
          :columns="state.columns.value"
          :data="state.filteredItems.value"
          :page="state.page.value"
          :page-size="state.pageSize.value"
          :hide-pagination="state.filteredItems.value.length <= 25"
          :is-loading="loading"
          item-label="tugas"
          :row-clickable="() => true"
          @row-click="
            (item: AssessmentItem) => (state.selectedItemId.value = item.id)
          "
          @update:page="state.page.value = $event"
          @update:page-size="state.updatePageSize"
        >
          <template #header-right>
            <SearchInput
              v-model="state.search.value"
              class="sm:w-48"
              label="Cari nama tugas"
            />
          </template>
          <template #mobile-toolbar>
            <SearchInput
              v-model="state.search.value"
              class="w-full"
              label="Cari nama tugas"
            />
          </template>
          <template #empty>
            <DataTableEmpty :message="state.emptyMessage.value" />
          </template>
        </DataTable>
      </CardContent>
    </Card>

    <TeachingItemDialog
      v-model:open="state.dialogOpen.value"
      :teaching-assignment-id="teachingAssignmentId"
      mode="sumatif"
      :editing-item="state.editingItem.value"
      :default-kktp="defaultKktp"
      @saved="emit('refresh')"
    />

    <ScoreExchangeDialog
      v-if="state.canExchange.value"
      v-model:open="state.exchangeOpen.value"
      :teaching-assignment-id="teachingAssignmentId"
      title="Impor / Ekspor Nilai"
      @imported="emit('refresh')"
    />
  </div>
</template>
