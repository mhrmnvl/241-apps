<script setup lang="ts">
import { computed, ref } from 'vue'
import { SearchInput } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import DirectoryEmployeeList from '@/features/correspondence/outgoing/components/DirectoryEmployeeList.vue'
import { useDirectoryLookup } from '@/features/correspondence/outgoing/composables/useDirectoryLookup'
import type { EmployeeLookupItem } from '@/features/correspondence/outgoing/types'

defineProps<{ linked: boolean; disabled?: boolean }>()

const emit = defineEmits<{ picked: [employee: EmployeeLookupItem | null] }>()

const searchTerm = ref('')
const { employees } = useDirectoryLookup(
  computed(() => 'EMPLOYEE'),
  computed(() => searchTerm.value),
)
</script>

<template>
  <div
    v-if="linked"
    class="flex items-center justify-between gap-2"
  >
    <p class="text-control text-muted-foreground">
      Nama dan NIP mengikuti data pegawai.
    </p>
    <Button
      type="button"
      size="xs"
      variant="outline"
      :disabled="disabled"
      data-testid="signer-unlink-employee"
      @click="emit('picked', null)"
    >
      Isi Sendiri
    </Button>
  </div>
  <div
    v-else
    class="space-y-2"
  >
    <SearchInput
      v-model="searchTerm"
      class="w-full sm:w-full"
      :disabled="disabled"
      label="Cari nama atau NIP pegawai"
    />
    <DirectoryEmployeeList
      :employees="employees"
      :disabled="disabled"
      @select="emit('picked', $event)"
    />
  </div>
</template>
