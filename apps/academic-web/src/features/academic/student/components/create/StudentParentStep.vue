<script setup lang="ts">
import { computed } from 'vue'
import { AlertCircle, Plus } from '@lucide/vue'
import type { ComboboxOption } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import type { ReferenceListItem } from '@/features/academic/reference-list'
import type { StudentWizardParent } from '../../types'
import StudentParentCard from './StudentParentCard.vue'

const props = defineProps<{
  parents: StudentWizardParent[]
  occupations: ReferenceListItem[]
  canReadOccupations: boolean
}>()

const emit = defineEmits<{
  addParent: []
  removeParent: [index: number]
  updateParent: [index: number, patch: Partial<StudentWizardParent>]
}>()

const occupationOptions = computed<ComboboxOption[]>(() =>
  props.occupations.map((o) => ({ value: o.id, label: o.name })),
)
</script>

<template>
  <div class="space-y-4">
    <Alert
      v-if="!canReadOccupations"
      role="status"
    >
      <AlertCircle class="size-4" />
      <AlertDescription>
        Daftar pekerjaan tidak dapat dimuat karena akun Anda tidak memiliki izin
        membaca data pekerjaan. Anda dapat melewati langkah ini dan menambahkan
        orang tua nanti.
      </AlertDescription>
    </Alert>

    <div class="flex items-center justify-between">
      <p class="text-sm text-muted-foreground">
        Opsional. Tambahkan data ayah, ibu, atau wali siswa.
      </p>
      <Button
        type="button"
        variant="outline"
        size="sm"
        :disabled="!canReadOccupations"
        @click="emit('addParent')"
      >
        <Plus class="size-4" />
        Tambah Orang Tua
      </Button>
    </div>

    <p
      v-if="parents.length === 0"
      class="rounded-lg border border-dashed p-6 text-center text-sm text-muted-foreground"
    >
      Belum ada data orang tua ditambahkan.
    </p>

    <StudentParentCard
      v-for="(parent, idx) in parents"
      :key="idx"
      :index="idx"
      :parent="parent"
      :occupation-options="occupationOptions"
      @remove="emit('removeParent', idx)"
      @update="(patch) => emit('updateParent', idx, patch)"
    />
  </div>
</template>
