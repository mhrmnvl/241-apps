<script setup lang="ts">
import { computed } from 'vue'
import { useRouter } from 'vue-router'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import type { AttentionStudent } from '../types'
import { createAttentionStudentColumns } from './attentionStudentsColumns'

defineProps<{
  students: AttentionStudent[]
  isLoading: boolean
}>()

const router = useRouter()

function openStudent(student: AttentionStudent) {
  void router.push(`/students/${student.studentId}`)
}

const columns = computed(() => createAttentionStudentColumns(openStudent))
</script>

<template>
  <Card
    gap="none"
    class="shadow-none"
  >
    <CardHeader standard>
      <CardTitle size="md">Santri Perlu Perhatian</CardTitle>
    </CardHeader>
    <CardContent variant="standard">
      <DataTable
        mobile="cards"
        :columns="columns"
        :data="students"
        :is-loading="isLoading"
        hide-pagination
        hide-per-page
        item-label="santri"
        @row-click="openStudent"
      >
        <template #empty>
          <DataTableEmpty
            message="Belum ada santri yang perlu perhatian khusus pada periode ini."
          />
        </template>
      </DataTable>
    </CardContent>
  </Card>
</template>
