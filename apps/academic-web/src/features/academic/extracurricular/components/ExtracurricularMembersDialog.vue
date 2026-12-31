<script setup lang="ts">
import { compareGrades } from '@mts241alikhlash/web-shared/utils/grade'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref, useId, watch } from 'vue'
import { Trash2 } from '@lucide/vue'
import { FormDialog, ServiceUnavailable } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { toast } from 'vue-sonner'
import {
  studentEnrollmentApi,
  type Classroom,
  type ClassroomEnrollment,
} from '@/features/academic/classroom'
import { extracurricularApi } from '../api/extracurricularApi'
import type { Extracurricular } from '../types'
import ExtracurricularMemberPicker from './ExtracurricularMemberPicker.vue'

const props = defineProps<{
  item: Extracurricular | null
  semesterId: string
  classrooms: Classroom[]
  canReadEnrollments: boolean
}>()

const open = defineModel<boolean>('open', { required: true })
const emit = defineEmits<{ saved: [] }>()

const id = useId()
const enrollments = ref<ClassroomEnrollment[]>([])
const memberIds = ref<Set<string>>(new Set())
const classroomId = ref('')
const picked = ref<Set<string>>(new Set())
const initialIds = ref<string[]>()
const loadError = ref('')
const attempt = ref(0)
const saving = ref(false)

const byId = computed(() => new Map(enrollments.value.map((e) => [e.id, e])))
const classroomCode = (cid: string) =>
  props.classrooms.find((c) => c.id === cid)?.code ?? '-'
const nameOf = (e: ClassroomEnrollment | undefined) =>
  e?.student?.user?.profile?.name ?? '-'

const members = computed(() =>
  [...memberIds.value]
    .map((eid) => byId.value.get(eid))
    .filter((e): e is ClassroomEnrollment => Boolean(e))
    .sort(
      (a, b) =>
        compareGrades(
          classroomCode(a.classroomId),
          classroomCode(b.classroomId),
        ) || nameOf(a).localeCompare(nameOf(b), 'id'),
    ),
)

const candidates = computed(() =>
  enrollments.value
    .filter(
      (e) => e.classroomId === classroomId.value && !memberIds.value.has(e.id),
    )
    .sort((a, b) => nameOf(a).localeCompare(nameOf(b), 'id')),
)

watch(
  [
    open,
    () => props.item?.id,
    () => props.semesterId,
    () => props.canReadEnrollments,
    attempt,
  ],
  async ([isOpen, clubId, semesterId, allowed], _, onCleanup) => {
    initialIds.value = undefined
    loadError.value = ''
    classroomId.value = ''
    picked.value.clear()
    enrollments.value = []
    memberIds.value.clear()
    if (!isOpen || !clubId || !semesterId || !allowed) return
    let current = true
    onCleanup(() => {
      current = false
    })
    try {
      const [roster, enrolled] = await Promise.all([
        extracurricularApi.members(clubId, semesterId),
        studentEnrollmentApi.list({ semesterId }),
      ])
      if (!current) return
      initialIds.value = roster
      memberIds.value = new Set(roster)
      enrollments.value = enrolled
    } catch (err) {
      if (current)
        loadError.value = readServiceError(err, 'Gagal memuat anggota.')
    }
  },
  { immediate: true },
)

watch(classroomId, () => {
  picked.value = new Set()
})

function toggle(eid: string, checked: boolean) {
  if (checked) picked.value.add(eid)
  else picked.value.delete(eid)
}

function addPicked() {
  for (const eid of picked.value) memberIds.value.add(eid)
  picked.value.clear()
}

async function save() {
  if (!props.item || !initialIds.value || saving.value) return
  saving.value = true
  try {
    await extracurricularApi.saveMembers(
      props.item.id,
      props.semesterId,
      [...memberIds.value],
      initialIds.value,
    )
    toast.success('Anggota disimpan.')
    emit('saved')
    open.value = false
  } catch (err) {
    toast.error(readServiceError(err, 'Gagal menyimpan anggota.'))
  } finally {
    saving.value = false
  }
}
</script>

<template>
  <FormDialog
    v-model:open="open"
    size="xl"
    :title="'Anggota · ' + item?.name"
    description="Anggota ekstrakurikuler semester ini."
    submit-label="Simpan"
    :submitting="saving"
    :submit-disabled="!initialIds"
    @submit="save"
  >
    <ServiceUnavailable
      v-if="loadError"
      subject="Daftar anggota"
      :message="loadError"
      :retry="() => attempt++"
    />
    <p v-else-if="!canReadEnrollments">
      Anda tidak dapat melihat daftar siswa.
    </p>
    <p
      v-else-if="!initialIds"
      class="text-sm text-muted-foreground"
    >
      Memuat…
    </p>
    <template v-else>
      <ExtracurricularMemberPicker
        v-model:classroom-id="classroomId"
        :id-prefix="id"
        :classrooms="classrooms"
        :candidates="candidates"
        :picked="picked"
        @toggle="toggle"
        @add-picked="addPicked"
      />

      <section class="space-y-2">
        <h3 class="text-sm font-medium">Anggota ({{ members.length }})</h3>
        <p
          v-if="members.length === 0"
          class="text-sm text-muted-foreground"
        >
          Belum ada anggota.
        </p>
        <ul
          v-else
          class="max-h-72 divide-y overflow-y-auto rounded-md border"
        >
          <li
            v-for="e in members"
            :key="e.id"
            class="flex items-center justify-between gap-2 px-4 py-1.5 text-sm"
          >
            <span>
              {{ nameOf(e) }}
              <span class="text-muted-foreground">
                · {{ classroomCode(e.classroomId) }}
              </span>
            </span>
            <Button
              type="button"
              variant="ghost"
              size="icon-sm"
              :aria-label="`Keluarkan ${nameOf(e)}`"
              @click="memberIds.delete(e.id)"
            >
              <Trash2 class="size-4" />
            </Button>
          </li>
        </ul>
      </section>
    </template>
  </FormDialog>
</template>
