<script setup lang="ts" generic="TItem extends object">
import { Plus } from '@lucide/vue'
import { DataTable, SearchInput } from '@mts241alikhlash/ui'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'

defineProps<{
  title: string
  createLabel: string
  searchLabel: string
  itemLabel: string
  canCreate: boolean
  columns: DataTableColumnDef<TItem>[]
  items: TItem[]
  isLoading: boolean
  errorMessage: string | null
  search: string
}>()

const emit = defineEmits<{
  'update:search': [value: string]
  create: []
  retry: []
}>()
</script>

<template>
  <div class="space-y-6 px-4 pb-4 pt-1 sm:px-6 sm:pb-6 sm:pt-2">
    <Card gap="none">
      <CardHeader standard>
        <CardTitle size="lg">{{ title }}</CardTitle>
        <Button
          v-if="canCreate"
          size="sm"
          @click="emit('create')"
        >
          <Plus class="size-4" />
          {{ createLabel }}
        </Button>
      </CardHeader>

      <CardContent variant="standard">
        <div class="space-y-4">
          <div class="flex items-center justify-between gap-4">
            <SearchInput
              :model-value="search"
              :label="searchLabel"
              @update:model-value="emit('update:search', $event ?? '')"
            />
          </div>

          <Alert
            v-if="errorMessage"
            variant="destructive"
          >
            <AlertTitle>Gagal Memuat Data</AlertTitle>
            <AlertDescription class="flex items-center justify-between gap-4">
              <span>{{ errorMessage }}</span>
              <Button
                type="button"
                variant="outline"
                size="sm"
                @click="emit('retry')"
              >
                Coba Lagi
              </Button>
            </AlertDescription>
          </Alert>

          <DataTable
            :columns="columns"
            :data="items"
            :is-loading="isLoading"
            :item-label="itemLabel"
          />
        </div>
      </CardContent>
    </Card>

    <slot />
  </div>
</template>
