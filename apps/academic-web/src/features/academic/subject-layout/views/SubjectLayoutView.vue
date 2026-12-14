<script setup lang="ts">
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyTitle,
} from '@mts241alikhlash/ui/empty'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { AcceptableValue } from '@mts241alikhlash/ui/select'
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

function handleGradeChange(value: AcceptableValue) {
  gradeId.value = typeof value === 'string' ? value : ''
}
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col p-4 sm:p-6">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Urutan Mapel</CardTitle>
        <div
          v-if="editing"
          class="flex items-center gap-2"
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
            {{ saving ? 'Menyimpan...' : 'Simpan' }}
          </Button>
        </div>
        <Button
          v-else-if="canUpdate"
          type="button"
          :disabled="!gradeId"
          @click="startEdit"
        >
          Ubah
        </Button>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col gap-4 overflow-auto px-4 pt-3 pb-4"
      >
        <Alert
          v-if="!canReadGrades"
          role="status"
        >
          <AlertDescription>
            Daftar tingkat kelas tidak dapat dimuat karena akun Anda tidak
            memiliki izin membaca data kelas.
          </AlertDescription>
        </Alert>

        <FloatingLabelField
          v-else
          label="Tingkat"
          floating
          class="md:w-64"
        >
          <Select
            :model-value="gradeId"
            @update:model-value="handleGradeChange"
          >
            <SelectTrigger class="w-full">
              <SelectValue placeholder="Pilih tingkat" />
            </SelectTrigger>
            <SelectContent>
              <SelectItem
                v-for="grade in grades"
                :key="grade.id"
                :value="grade.id"
              >
                {{ gradeText(grade.name) }}
              </SelectItem>
            </SelectContent>
          </Select>
        </FloatingLabelField>

        <p
          v-if="error"
          role="alert"
          class="text-sm text-destructive"
        >
          {{ error }}
        </p>
        <p
          v-if="saved"
          role="status"
          class="text-sm text-primary"
        >
          Susunan mapel tersimpan.
        </p>

        <SubjectLayoutRowList
          v-if="gradeId"
          :rows="rows"
          :editing="editing"
          @update-parent="updateParent"
          @move="move"
        />

        <Empty v-else>
          <EmptyHeader>
            <EmptyTitle>Pilih kelas</EmptyTitle>
            <EmptyDescription>
              Susunan mapel dimuat setelah tingkat dipilih.
            </EmptyDescription>
          </EmptyHeader>
        </Empty>
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
