<script setup lang="ts">
import { computed } from 'vue'
import { RouterLink, useRouter } from 'vue-router'
import { FilePlus2, X } from '@lucide/vue'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import LettersDataTable from '../components/LettersDataTable.vue'
import { createLetterColumns } from '../components/lettersColumns'
import { useLetters } from '../composables/useLetters'
import type { LetterSummary } from '../types'

const router = useRouter()
const { hasPermission } = useAuthSession()

const canCreate = computed(() => hasPermission('counseling-letters.create'))
const canUpdate = computed(() => hasPermission('counseling-letters.update'))
const canDelete = computed(() => hasPermission('counseling-letters.delete'))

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
    onDelete: async (row) => {
      await deleteMutation.mutateAsync(row.id)
      return true
    },
  }),
)
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Surat Internal</CardTitle>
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
            <FilePlus2 aria-hidden="true" />
            Buat Surat
          </RouterLink>
        </Button>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <div
          v-if="studentId"
          class="flex items-center gap-2"
        >
          <Badge
            variant="secondary"
            class="gap-2"
          >
            <span>Filter santri aktif</span>
            <button
              type="button"
              aria-label="Hapus filter santri"
              @click="studentId = ''"
            >
              <X class="size-3" />
            </button>
          </Badge>
        </div>

        <Alert
          v-if="isError"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat daftar surat internal</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Terjadi kesalahan saat mengambil daftar surat.</span>
            <Button
              type="button"
              variant="outline"
              @click="() => void refetch()"
            >
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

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
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
