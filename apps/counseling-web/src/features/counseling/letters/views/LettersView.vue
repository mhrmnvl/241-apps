<script setup lang="ts">
import { PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import { computed } from 'vue'
import { RouterLink, useRouter } from 'vue-router'
import { FilePlus2, X } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import LettersDataTable from '../components/LettersDataTable.vue'
import { createLetterColumns } from '../components/lettersColumns'
import { useLetters } from '../composables/useLetters'
import type { LetterSummary } from '../types'

const router = useRouter()
const { can } = useRoleGuard()

const canCreate = computed(() => can('counseling-letters.create'))
const canUpdate = computed(() => can('counseling-letters.update'))
const canDelete = computed(() => can('counseling-letters.delete'))

const {
  page,
  pageSize,
  search,
  letterType,
  status,
  letterYear,
  studentId,
  sort,
  letters,
  totalItems,
  isPending,
  isError,
  refetch,
  deleteMutation,
} = useLetters()

function openDetail(row: LetterSummary) {
  void router.push(`/letters/${row.id}`)
}

function openEdit(row: LetterSummary) {
  void router.push(`/letters/${row.id}/edit`)
}

function openPrint(row: LetterSummary) {
  void router.push(`/letters/${row.id}/print`)
}

function resetFilters() {
  letterType.value = 'ALL'
  status.value = 'ALL'
  letterYear.value = 'ALL'
  studentId.value = ''
}

const columns = computed(() =>
  createLetterColumns({
    canUpdate: canUpdate.value,
    canDelete: canDelete.value,
    onView: openDetail,
    onEdit: openEdit,
    onPrint: openPrint,
    onDelete: (row) => deleteMutation.mutateAsync(row.id),
  }),
)
</script>

<template>
  <PageCard title="Surat Internal">
    <template #actions>
      <Button
        v-if="canCreate"
        as-child
        data-testid="create-letter-button"
      >
        <RouterLink
          :to="{
            path: '/letters/create',
            query: studentId ? { studentId } : undefined,
          }"
        >
          <FilePlus2 aria-hidden="true" /> Buat Surat
        </RouterLink>
      </Button>
    </template>
    <div
      v-if="studentId"
      class="flex items-center gap-2"
    >
      <Badge
        variant="secondary"
        class="gap-2"
      >
        <span>Filter siswa aktif</span>
        <button
          type="button"
          aria-label="Hapus filter siswa"
          @click="studentId = ''"
        >
          <X class="size-3" />
        </button>
      </Badge>
    </div>
    <ServiceUnavailable
      v-if="isError"
      subject="Daftar surat internal"
      message="Terjadi kesalahan saat mengambil daftar surat."
      :retry="() => void refetch()"
    />
    <LettersDataTable
      v-else
      v-model:page="page"
      v-model:page-size="pageSize"
      v-model:sort="sort"
      v-model:search="search"
      v-model:letter-type="letterType"
      v-model:status="status"
      v-model:letter-year="letterYear"
      :columns="columns"
      :letters="letters"
      :total-items="totalItems"
      :is-loading="isPending"
      @row-click="openDetail"
      @reset-filters="resetFilters"
    />
  </PageCard>
</template>
