<script setup lang="ts">
import { computed, ref, toRef } from 'vue'
import { CheckCheck, Loader2, Save } from '@lucide/vue'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from '@mts241alikhlash/ui/dropdown-menu'
import { usePredicateWords } from '@/features/assessment/rapor-format'
import {
  EXTRA_ALL_VALUE,
  useExtracurricularScoreFilter,
} from '../composables/useExtracurricularScoreFilter'
import ExtracurricularDescriptionDialog from './ExtracurricularDescriptionDialog.vue'
import ExtracurricularScoreFilters from './ExtracurricularScoreFilters.vue'
import { createExtracurricularColumns } from './extracurricularColumns'
import type { ExtracurricularGrade, ExtracurricularScore } from '../types'

const props = defineProps<{
  extracurricularId: string
  members: ExtracurricularScore[]
  loading: boolean
  saving: boolean
  dirty: boolean
  canManage: boolean
}>()

const emit = defineEmits<{
  updateRow: [
    enrollmentId: string,
    patch: { grade?: ExtracurricularGrade | null; description?: string | null },
  ]
  save: []
}>()

const { predicateOptions } = usePredicateWords()
const descriptionDialogOpen = ref(false)
const descriptionTarget = ref<ExtracurricularScore | null>(null)

const {
  selectedGrade,
  selectedClassroom,
  search,
  gradeOptions,
  classroomOptions,
  filteredMembers,
} = useExtracurricularScoreFilter(
  toRef(props, 'extracurricularId'),
  toRef(props, 'members'),
)

const gradedCount = computed(
  () => props.members.filter((m) => Boolean(m.grade)).length,
)

function applyBulkGrade(grade: ExtracurricularGrade) {
  for (const member of filteredMembers.value) {
    emit('updateRow', member.enrollmentId, { grade })
  }
}

function openDescriptionDialog(row: ExtracurricularScore) {
  descriptionTarget.value = row
  descriptionDialogOpen.value = true
}

function handleSaveDescription(enrollmentId: string, description: string) {
  emit('updateRow', enrollmentId, { description: description || null })
}

const memberColumns = computed(() =>
  createExtracurricularColumns({
    predicateOptions: () => predicateOptions.value,
    canManage: () => props.canManage,
    onUpdate: (enrollmentId, patch) => emit('updateRow', enrollmentId, patch),
    onEditDescription: openDescriptionDialog,
  }),
)
</script>

<template>
  <Card
    gap="none"
    class="flex min-h-0 flex-1 flex-col overflow-hidden"
  >
    <CardHeader standard>
      <CardTitle size="md">Penilaian</CardTitle>
    </CardHeader>

    <CardContent
      variant="standard"
      class="flex min-h-0 flex-1 flex-col overflow-auto"
    >
      <DataTable
        mobile="cards"
        :columns="memberColumns"
        :data="filteredMembers"
        :is-loading="loading"
        item-label="anggota"
        hide-pagination
      >
        <template #filters>
          <ExtracurricularScoreFilters
            v-model:grade="selectedGrade"
            v-model:classroom="selectedClassroom"
            :grade-options="gradeOptions"
            :classroom-options="classroomOptions"
            :all-value="EXTRA_ALL_VALUE"
          />
        </template>

        <template #header-right>
          <div class="flex items-center gap-2">
            <DropdownMenu v-if="canManage && filteredMembers.length > 0">
              <DropdownMenuTrigger as-child>
                <Button variant="outline">
                  <CheckCheck />
                  Isi Semua
                </Button>
              </DropdownMenuTrigger>
              <DropdownMenuContent align="end">
                <DropdownMenuItem
                  v-for="opt in predicateOptions"
                  :key="opt.value"
                  @click="applyBulkGrade(opt.value)"
                >
                  {{ opt.label }}
                </DropdownMenuItem>
              </DropdownMenuContent>
            </DropdownMenu>
            <SearchInput
              v-model="search"
              class="sm:w-48"
              label="Cari nama atau NIS"
            />
          </div>
        </template>

        <template #mobile-toolbar>
          <SearchInput
            v-model="search"
            class="w-full"
            label="Cari nama atau NIS"
          />
        </template>

        <template #empty>
          <DataTableEmpty
            :message="
              members.length === 0
                ? 'Belum ada anggota terdaftar.'
                : 'Tidak ada anggota yang cocok dengan filter.'
            "
          />
        </template>
      </DataTable>
    </CardContent>

    <CardFooter
      v-if="canManage && members.length > 0"
      class="justify-between"
    >
      <p class="text-xs text-muted-foreground">
        <span class="font-medium text-foreground">{{ gradedCount }}</span>
        dari
        <span class="font-medium text-foreground">{{ members.length }}</span>
        siswa sudah dinilai
      </p>
      <Button
        :disabled="saving || !dirty"
        @click="emit('save')"
      >
        <Loader2
          v-if="saving"
          class="animate-spin"
        />
        <Save v-else />
        Simpan
      </Button>
    </CardFooter>
  </Card>

  <ExtracurricularDescriptionDialog
    v-model:open="descriptionDialogOpen"
    :target="descriptionTarget"
    @save="handleSaveDescription"
  />
</template>
