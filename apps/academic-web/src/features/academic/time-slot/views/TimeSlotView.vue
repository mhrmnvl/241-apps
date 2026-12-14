<script setup lang="ts">
import { ref } from 'vue'
import { Loader2, Plus, Save } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import TimeSlotManageTable from '../components/TimeSlotManageTable.vue'

const { can } = useRoleGuard()
const tableRef = ref<InstanceType<typeof TimeSlotManageTable> | null>(null)
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col p-4 sm:p-6">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Jam Pelajaran</CardTitle>
        <Button
          v-if="can('time-slots.create')"
          type="button"
          @click="tableRef?.addRow()"
        >
          <Plus class="size-4" />
          Tambah Baris
        </Button>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col gap-4 overflow-auto px-4 pt-3 pb-4"
      >
        <TimeSlotManageTable
          ref="tableRef"
          :can-edit="can('time-slots.update')"
          :can-delete="can('time-slots.delete')"
        />
      </CardContent>

      <CardFooter
        v-if="can('time-slots.update')"
        class="justify-end border-t px-4 py-3"
      >
        <Button
          type="button"
          :disabled="!tableRef?.hasChanges || tableRef?.loading"
          @click="void tableRef?.saveAll()"
        >
          <Loader2
            v-if="tableRef?.loading"
            class="size-4 animate-spin"
          />
          <Save
            v-else
            class="size-4"
          />
          Simpan
        </Button>
      </CardFooter>
      <CardFooter
        v-else
        plain
      />
    </Card>
  </div>
</template>
