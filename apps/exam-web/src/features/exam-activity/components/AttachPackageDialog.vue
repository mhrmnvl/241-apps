<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { ref, watch } from 'vue'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { FormDialog, SelectFilter } from '@mts241alikhlash/ui'
import { toast } from 'vue-sonner'
import { examPackageApi } from '@/features/exam-package/api/examPackageApi'
import { classroomApi } from '@/features/lookup/classroom'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import { examActivityApi } from '../api/examActivityApi'
import type { ClassroomOption, ExamActivityRecord } from '../types'

const props = defineProps<{
  open: boolean
  activity: ExamActivityRecord | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  attached: []
}>()

const packages = ref<{ value: string; label: string }[]>([])
const classrooms = ref<ClassroomOption[]>([])
const packageId = ref('')
const classroomIds = ref<string[]>([])
const loading = ref(false)
const saving = ref(false)
const error = ref<string | null>(null)

async function loadOptions(activity: ExamActivityRecord): Promise<void> {
  loading.value = true
  error.value = null
  try {
    const [packs, rooms] = await Promise.all([
      fetchAllPages((page, limit) =>
        examPackageApi.getPackages({
          page,
          limit,
          subjectId: activity.subjectId,
          gradeId: activity.gradeId,
        }),
      ),
      fetchAllPages((page, limit) =>
        classroomApi.getClassrooms({ page, limit }),
      ),
    ])
    packages.value = packs
      .filter((item) => item.status === 'APPROVED' || item.status === 'LOCKED')
      .map((item) => ({
        value: item.id,
        label: item.title,
      }))
    classrooms.value = rooms
      .filter((room) => room.gradeId === activity.gradeId)
      .map((room) => ({
        id: room.id,
        gradeId: room.gradeId,
        label: room.displayName,
      }))
  } catch (err: unknown) {
    error.value = readServiceError(err, 'Daftar paket dan kelas gagal dimuat.')
  } finally {
    loading.value = false
  }
}

watch(
  () => [props.open, props.activity],
  () => {
    if (!props.open || props.activity === null) return
    packageId.value = ''
    classroomIds.value = []
    void loadOptions(props.activity)
  },
  { immediate: true },
)

function toggleClassroom(id: string, checked: boolean): void {
  classroomIds.value = checked
    ? [...classroomIds.value, id]
    : classroomIds.value.filter((item) => item !== id)
}

async function submit(): Promise<void> {
  const activity = props.activity
  if (activity === null) return
  saving.value = true
  try {
    await examActivityApi.attachPackage(activity.id, {
      packageId: packageId.value,
      classroomIds: [...classroomIds.value],
    })
    toast.success('Paket soal dipasang dan jadwal kelas dibuat')
    emit('attached')
    emit('update:open', false)
  } catch (err: unknown) {
    toast.error(readServiceError(err, 'Paket soal gagal dipasang.'))
  } finally {
    saving.value = false
  }
}
</script>

<template>
  <FormDialog
    :open="open"
    title="Pasang Paket Soal"
    description="Pilih paket yang sudah disetujui untuk mata pelajaran dan tingkat kegiatan ini."
    submit-label="Pasang paket"
    submitting-label="Memasang..."
    :submitting="saving"
    :submit-disabled="packageId === '' || classroomIds.length === 0"
    :error-message="error"
    @update:open="emit('update:open', $event)"
    @submit="submit"
  >
    <SelectFilter
      v-model="packageId"
      label="Paket soal"
      :options="packages"
      :disabled="loading"
      class="w-full"
    />
    <fieldset class="grid gap-1">
      <legend>Kelas yang ikut</legend>
      <p v-if="!loading && classrooms.length === 0">
        Belum ada kelas aktif pada tingkat ini.
      </p>
      <label
        v-for="room in classrooms"
        :key="room.id"
        class="flex items-center gap-2"
      >
        <Checkbox
          :model-value="classroomIds.includes(room.id)"
          @update:model-value="toggleClassroom(room.id, $event === true)"
        />
        <span>{{ room.label }}</span>
      </label>
    </fieldset>
  </FormDialog>
</template>
