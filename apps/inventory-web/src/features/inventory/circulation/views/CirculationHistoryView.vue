<script setup lang="ts">
import { computed } from 'vue'
import { DataTable } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { clampPageLimit } from '@/shared/format'
import { useInventoryMetadata } from '../../reference-data/composables/useInventoryMetadata'
import { createHistoryColumns } from '../components/historyColumns'
import { useHistories } from '../composables/useHistories'

const { metadata } = useInventoryMetadata()
const { page, pageSize, histories, totalItems, isPending, loadError, refetch } =
  useHistories()

const columns = computed(() =>
  createHistoryColumns({
    rowOffset: (page.value - 1) * clampPageLimit(pageSize.value),
    metadata: metadata.value,
  }),
)
</script>

<template>
  <div class="space-y-6 px-4 pb-4 pt-1 sm:px-6 sm:pb-6 sm:pt-2">
    <Card gap="none">
      <CardHeader standard>
        <div>
          <CardTitle size="lg">Riwayat Sirkulasi Aset</CardTitle>
          <p class="mt-1 text-sm text-muted-foreground">
            Pantau seluruh mutasi, peminjaman, dan pengembalian logistik
            sekolah.
          </p>
        </div>
      </CardHeader>
      <CardContent variant="standard">
        <div class="space-y-4">
          <Alert
            v-if="loadError"
            variant="destructive"
          >
            <AlertTitle>Gagal Memuat Riwayat Sirkulasi</AlertTitle>
            <AlertDescription class="flex items-center justify-between gap-4">
              <span>{{ loadError }}</span>
              <Button
                type="button"
                variant="outline"
                size="sm"
                @click="void refetch()"
              >
                Coba Lagi
              </Button>
            </AlertDescription>
          </Alert>

          <DataTable
            :columns="columns"
            :data="histories"
            :total-items="totalItems"
            :page="page"
            :page-size="clampPageLimit(pageSize)"
            :is-loading="isPending"
            item-label="riwayat"
            @update:page="page = $event"
            @update:page-size="pageSize = clampPageLimit($event)"
          />
        </div>
      </CardContent>
    </Card>
  </div>
</template>
