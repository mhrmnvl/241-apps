<script setup lang="ts">
import { Trash2 } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { Button } from '@mts241alikhlash/ui/button'
import {
  type AcceptableValue,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { useQuery } from '@tanstack/vue-query'
import { computed } from 'vue'
import { notifyEmployeeError } from '@/shared/api/errorMessage'
import type { Position } from '../../position/types'
import { employeeApi } from '../api/employeeApi'
import { useEmployeeMutations } from '../composables/useEmployeeMutations'
import { employeeKeys } from '../composables/useEmployees'

const props = defineProps<{
  employeeId: string
  positions: Position[]
}>()

const { can } = useRoleGuard()
const { addPositionMutation, removePositionMutation } = useEmployeeMutations()

const { data, isError } = useQuery({
  queryKey: computed(() => employeeKeys.positions(props.employeeId)),
  queryFn: () => employeeApi.listPositions(props.employeeId),
})

const extras = computed(
  () => data.value?.filter((held) => !held.isPrimary) ?? [],
)
const choices = computed(() => {
  const held = new Set(data.value?.map((item) => item.positionId))
  return props.positions.filter((position) => !held.has(position.id))
})
const isSaving = computed(
  () =>
    addPositionMutation.isPending.value ||
    removePositionMutation.isPending.value,
)

function add(positionId: AcceptableValue) {
  if (typeof positionId !== 'string') return
  addPositionMutation.mutate(
    { employeeId: props.employeeId, positionId },
    {
      onError: (error) => {
        notifyEmployeeError(error, 'Gagal menambah jabatan.')
      },
    },
  )
}

function remove(id: string) {
  removePositionMutation.mutate(
    { employeeId: props.employeeId, id },
    {
      onError: (error) => {
        notifyEmployeeError(error, 'Gagal menghapus jabatan.')
      },
    },
  )
}
</script>

<template>
  <section
    aria-label="Jabatan tambahan"
    class="space-y-2 text-sm"
  >
    <p class="font-medium">
      Jabatan tambahan
      <span class="font-normal text-muted-foreground">
        (perubahannya langsung tersimpan)
      </span>
    </p>
    <p
      v-if="isError"
      role="alert"
      class="text-destructive"
    >
      Jabatan tambahan belum dapat dimuat.
    </p>
    <template v-else-if="data">
      <ul
        v-if="extras.length > 0"
        class="divide-y rounded-md border"
      >
        <li
          v-for="held in extras"
          :key="held.id"
          class="flex items-center justify-between px-3 py-1"
        >
          {{ held.position.name }}
          <Button
            v-if="can('employees.delete')"
            type="button"
            size="icon"
            variant="ghost"
            :aria-label="`Hapus jabatan ${held.position.name}`"
            :disabled="isSaving"
            @click="remove(held.id)"
          >
            <Trash2 class="size-4" />
          </Button>
        </li>
      </ul>
      <p
        v-else
        class="text-muted-foreground"
      >
        Belum ada jabatan tambahan.
      </p>
      <Select
        v-if="can('employees.create')"
        model-value=""
        :disabled="isSaving"
        @update:model-value="add"
      >
        <SelectTrigger
          class="w-full"
          aria-label="Tambah jabatan"
        >
          <SelectValue placeholder="Tambah jabatan..." />
        </SelectTrigger>
        <SelectContent>
          <SelectItem
            v-for="position in choices"
            :key="position.id"
            :value="position.id"
          >
            {{ position.name }}
          </SelectItem>
        </SelectContent>
      </Select>
    </template>
  </section>
</template>
