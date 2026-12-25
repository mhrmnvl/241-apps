<script setup lang="ts">
import { computed } from 'vue'
import { AlertCircle, CheckCircle2, Loader2, Save } from '@lucide/vue'
import { PageCard, SelectFilter } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyTitle,
} from '@mts241alikhlash/ui/empty'
import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import SubjectLayoutRowList from '../components/SubjectLayoutRowList.vue'
import { useSubjectLayout } from '../composables/useSubjectLayout'

const {
  grades,
  gradeId,
  rows,
  editing,
  error,
  saved,
  saving,
  canReadGrades,
  canUpdate,
  startEdit,
  cancelEdit,
  save,
  updateParent,
  move,
} = useSubjectLayout()

const gradeOptions = computed(() =>
  grades.value.map(({ id, name }) => ({ value: id, label: gradeText(name) })),
)
</script>

<template>
  <PageCard title="Urutan Mapel">
    <template
      v-if="canUpdate && !editing"
      #actions
    >
      <Button
        type="button"
        class="shrink-0"
        :disabled="!gradeId"
        @click="startEdit"
      >
        Ubah
      </Button>
    </template>

    <Alert
      v-if="!canReadGrades"
      role="status"
    >
      <AlertCircle class="size-4" />
      <AlertDescription>
        Daftar tingkat kelas tidak dapat dimuat karena akun Anda tidak memiliki
        izin membaca data kelas.
      </AlertDescription>
    </Alert>

    <SelectFilter
      v-else
      v-model="gradeId"
      label="Tingkat"
      placeholder="Pilih tingkat"
      :options="gradeOptions"
    />

    <Alert
      v-if="error"
      variant="destructive"
      role="alert"
    >
      <AlertCircle class="size-4" />
      <AlertDescription>{{ error }}</AlertDescription>
    </Alert>

    <Alert
      v-if="saved"
      role="status"
    >
      <CheckCircle2 class="size-4" />
      <AlertDescription>Susunan mapel tersimpan.</AlertDescription>
    </Alert>

    <SubjectLayoutRowList
      v-if="gradeId"
      :rows="rows"
      :editing="editing"
      @update-parent="updateParent"
      @move="move"
    />

    <Empty v-else>
      <EmptyHeader>
        <EmptyTitle>Pilih tingkat</EmptyTitle>
        <EmptyDescription>
          Susunan mapel dimuat setelah tingkat dipilih.
        </EmptyDescription>
      </EmptyHeader>
    </Empty>

    <template
      v-if="editing"
      #footer
    >
      <Button
        type="button"
        variant="outline"
        :disabled="saving"
        @click="cancelEdit"
      >
        Batal
      </Button>
      <Button
        type="button"
        :disabled="saving || rows.length === 0"
        @click="void save()"
      >
        <Loader2
          v-if="saving"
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
