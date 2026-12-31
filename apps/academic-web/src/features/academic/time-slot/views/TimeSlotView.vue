<script setup lang="ts">
import { ref } from 'vue'
import { Loader2, Plus, Save } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { UnsavedChangesDialog } from '@mts241alikhlash/platform/layout'
import { PageCard } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import TimeSlotManageTable from '../components/TimeSlotManageTable.vue'

const { can } = useRoleGuard()
const tableRef = ref<InstanceType<typeof TimeSlotManageTable> | null>(null)
</script>

<template>
  <PageCard title="Jam Pelajaran">
    <template
      v-if="can('time-slots.create')"
      #actions
    >
      <Button
        type="button"
        class="shrink-0"
        :disabled="tableRef?.loadFailed"
        @click="tableRef?.addRow()"
      >
        <Plus class="size-4" />
        Tambah Baris
      </Button>
    </template>

    <TimeSlotManageTable
      ref="tableRef"
      :can-edit="can('time-slots.update')"
      :can-delete="can('time-slots.delete')"
    />

    <template #dialogs>
      <UnsavedChangesDialog :has-changes="Boolean(tableRef?.hasChanges)" />
    </template>

    <template
      v-if="can('time-slots.update')"
      #footer
    >
      <Button
        type="button"
        :disabled="
          !tableRef?.hasChanges || tableRef?.loading || tableRef?.loadFailed
        "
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
    </template>
  </PageCard>
</template>
