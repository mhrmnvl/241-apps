<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import { useRouter } from 'vue-router'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { createTopTitlesColumns } from '../components/topTitlesColumns'
import { useLibraryDashboard } from '../composables/useLibraryDashboard'
import type { TopBorrowedTitle } from '../types'

const router = useRouter()
const { dashboard, topTitles, isPending, isError, refetch } =
  useLibraryDashboard()

function openTitle(item: TopBorrowedTitle) {
  void router.push(`/catalog/${item.titleId}`)
}

const columns = computed(() => createTopTitlesColumns(openTitle))
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Dasbor</CardTitle>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <Alert
          v-if="isError"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat ringkasan perpustakaan</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Terjadi kesalahan saat mengambil data dasbor.</span>
            <Button
              type="button"
              variant="outline"
              @click="() => void refetch()"
            >
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

        <template v-else>
          <div
            v-if="isPending"
            class="grid gap-4 sm:grid-cols-2 lg:grid-cols-4"
          >
            <Skeleton
              v-for="idx in 4"
              :key="idx"
              class="h-24 w-full rounded-lg"
            />
          </div>

          <div
            v-else-if="dashboard"
            class="grid gap-4 sm:grid-cols-2 lg:grid-cols-4"
          >
            <Card class="shadow-none">
              <CardContent variant="standard">
                <p class="text-xs font-medium text-muted-foreground">
                  Koleksi Buku
                </p>
                <p class="mt-1 text-2xl font-semibold tabular-nums">
                  {{ dashboard.totalTitles }}
                </p>
                <p class="mt-0.5 text-xs text-muted-foreground tabular-nums">
                  {{ dashboard.totalCopies }} eksemplar ({{
                    dashboard.availableCopies
                  }}
                  tersedia)
                </p>
              </CardContent>
            </Card>

            <Card class="shadow-none">
              <CardContent variant="standard">
                <p class="text-xs font-medium text-muted-foreground">
                  Pinjaman Aktif
                </p>
                <p class="mt-1 text-2xl font-semibold tabular-nums">
                  {{ dashboard.activeLoans }}
                </p>
                <p class="mt-0.5 text-xs text-muted-foreground tabular-nums">
                  {{ dashboard.borrowedCopies }} eksemplar dipinjam ·
                  {{ dashboard.maintenanceCopies }} perbaikan
                </p>
              </CardContent>
            </Card>

            <Card class="shadow-none">
              <CardContent variant="standard">
                <p class="text-xs font-medium text-muted-foreground">
                  Terlambat
                </p>
                <p
                  class="mt-1 text-2xl font-semibold tabular-nums"
                  :class="dashboard.overdueLoans > 0 ? 'text-destructive' : ''"
                >
                  {{ dashboard.overdueLoans }}
                </p>
                <p class="mt-0.5 text-xs text-muted-foreground">
                  Pinjaman melewati jatuh tempo
                </p>
              </CardContent>
            </Card>

            <Card class="shadow-none">
              <CardContent variant="standard">
                <p class="text-xs font-medium text-muted-foreground">
                  Denda Belum Lunas
                </p>
                <p class="mt-1 text-2xl font-semibold tabular-nums">
                  {{ formatRupiah(dashboard.unpaidFinesRupiah) }}
                </p>
                <p class="mt-0.5 text-xs text-muted-foreground tabular-nums">
                  {{ dashboard.unpaidFinesCount }} tagihan aktif
                </p>
              </CardContent>
            </Card>
          </div>

          <Card
            gap="none"
            class="shadow-none"
          >
            <CardHeader standard>
              <CardTitle size="md">Judul Terbanyak Dipinjam</CardTitle>
            </CardHeader>
            <CardContent variant="standard">
              <DataTable
                mobile="cards"
                :columns="columns"
                :data="topTitles"
                :is-loading="isPending"
                hide-pagination
                hide-per-page
                item-label="judul"
                @row-click="openTitle"
              >
                <template #empty>
                  <DataTableEmpty
                    message="Belum ada data peminjaman buku untuk ditampilkan."
                  />
                </template>
              </DataTable>
            </CardContent>
          </Card>
        </template>
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
