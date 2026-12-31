<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref, useId, watch } from 'vue'
import type { AcceptableValue } from '@mts241alikhlash/ui/select'
import { toast } from 'vue-sonner'
import {
  studentEnrollmentApi,
  type Classroom,
  type ClassroomEnrollment,
} from '@/features/academic/classroom'
import PublicMarkField from '@/features/academic/shared/PublicMarkField.vue'
import { usePublicMark } from '@/features/academic/shared/publicMark'
import { achievementApi } from '../api/achievementApi'
import { achievementFormSchema } from '../schemas/achievementSchema'
import type { Achievement, CompetitionRef } from '../types'
import AchievementFormFields from './AchievementFormFields.vue'

const props = defineProps<{
  item: Achievement | null
  semesterId: string
  classrooms: Classroom[]
  fields: CompetitionRef[]
  levels: CompetitionRef[]
  canReadEnrollments: boolean
  canPublish: boolean
}>()

const open = defineModel<boolean>('open', { required: true })
const emit = defineEmits<{ saved: [] }>()

const NONE = 'none'
const id = useId()
const classroomId = ref('')
const enrollmentId = ref('')
const students = ref<ClassroomEnrollment[]>([])
const name = ref('')
const fieldId = ref(NONE)
const levelId = ref(NONE)
const rank = ref('')
const achievedOn = ref('')
const isPublic = ref(false)
const { isChosenByPerson, handleMarkUpdate } = usePublicMark((value) => {
  isPublic.value = value
})
const saving = ref(false)
const studentError = ref<string | undefined>()
const nameError = ref<string | undefined>()

const studentOptions = computed(() =>
  students.value
    .filter((e) => e.classroomId === classroomId.value)
    .map((e) => ({ id: e.id, name: e.student?.user?.profile?.name ?? '-' }))
    .sort((a, b) => a.name.localeCompare(b.name, 'id')),
)

watch(
  open,
  async (isOpen) => {
    if (!isOpen) return
    classroomId.value = ''
    enrollmentId.value = props.item?.enrollmentId ?? ''
    name.value = props.item?.name ?? ''
    fieldId.value = props.item?.fieldId ?? NONE
    levelId.value = props.item?.levelId ?? NONE
    rank.value = props.item?.rank ?? ''
    achievedOn.value = props.item?.achievedOn ?? ''
    isPublic.value = props.item?.isPublic ?? false
    isChosenByPerson.value = false
    studentError.value = undefined
    nameError.value = undefined
    if (props.item || !props.canReadEnrollments || !props.semesterId) return
    try {
      students.value = await studentEnrollmentApi.list({
        semesterId: props.semesterId,
      })
    } catch (err) {
      toast.error(readServiceError(err, 'Gagal memuat daftar siswa.'))
    }
  },
  { immediate: true },
)

function chooseClassroom(value: AcceptableValue) {
  classroomId.value = typeof value === 'string' ? value : ''
  enrollmentId.value = ''
}

async function submit() {
  studentError.value = undefined
  nameError.value = undefined
  const parsed = achievementFormSchema.safeParse({
    enrollmentId: enrollmentId.value,
    name: name.value,
    fieldId: fieldId.value,
    levelId: levelId.value,
    rank: rank.value,
    achievedOn: achievedOn.value,
  })
  if (!parsed.success) {
    for (const issue of parsed.error.issues) {
      if (issue.path[0] === 'enrollmentId') studentError.value = issue.message
      if (issue.path[0] === 'name') nameError.value = issue.message
    }
    return
  }

  saving.value = true
  try {
    const payload = {
      enrollmentId: parsed.data.enrollmentId,
      semesterId: props.item?.semesterId ?? props.semesterId,
      name: parsed.data.name,
      fieldId: parsed.data.fieldId === NONE ? null : parsed.data.fieldId,
      levelId: parsed.data.levelId === NONE ? null : parsed.data.levelId,
      rank: parsed.data.rank || null,
      achievedOn: parsed.data.achievedOn || null,
      ...(props.canPublish && isChosenByPerson.value
        ? { isPublic: isPublic.value }
        : {}),
    }
    if (props.item) await achievementApi.update(props.item.id, payload)
    else await achievementApi.create(payload)
    toast.success('Prestasi disimpan.')
    emit('saved')
    open.value = false
  } catch (err) {
    toast.error(readServiceError(err, 'Gagal menyimpan prestasi.'))
  } finally {
    saving.value = false
  }
}
</script>

<template>
  <FormDialog
    v-model:open="open"
    :title="item ? 'Ubah Prestasi' : 'Tambah Prestasi'"
    description="Prestasi siswa yang dicetak di rapor semester ini."
    submit-label="Simpan"
    submitting-label="Menyimpan..."
    :submitting="saving"
    size="xl"
    two-columns
    @submit="submit"
  >
    <AchievementFormFields
      v-model:enrollment-id="enrollmentId"
      v-model:name="name"
      v-model:field-id="fieldId"
      v-model:level-id="levelId"
      v-model:rank="rank"
      v-model:achieved-on="achievedOn"
      :id-prefix="id"
      :is-editing="Boolean(item)"
      :none-value="NONE"
      :classroom-id="classroomId"
      :student-error="studentError"
      :name-error="nameError"
      :classrooms="classrooms"
      :student-options="studentOptions"
      :fields="fields"
      :levels="levels"
      @choose-classroom="chooseClassroom"
    />
    <PublicMarkField
      v-if="canPublish"
      :id="`${id}-is-public`"
      :model-value="isPublic"
      :disabled="saving"
      class="sm:col-span-2"
      label="Tampilkan di Situs"
      hint="Jika ditampilkan, semua orang dapat membaca nama prestasi dan keterangannya, jadi jangan tulis nama siswa."
      @update:model-value="handleMarkUpdate"
    />
  </FormDialog>
</template>
