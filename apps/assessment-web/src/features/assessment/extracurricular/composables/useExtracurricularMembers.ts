import { compareGrades } from '@mts241alikhlash/web-shared/utils/grade'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref, watch, type Ref } from 'vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { toast } from 'vue-sonner'
import {
  studentEnrollmentApi,
  type StudentEnrollment,
} from '@/features/lookup/classroom'
import { extracurricularApi } from '../api/extracurricularApi'

export function useExtracurricularMembers(options: {
  open: Ref<boolean>
  item: Ref<{ id: string; name: string } | null>
  semesterId: Ref<string>
  onSaved: () => void
}) {
  const { can } = useRoleGuard()
  const canReadEnrollments = computed(() => can('enrollments.read'))

  const enrollments = ref<StudentEnrollment[]>([])
  const memberIds = ref(new Set<string>())
  const classroomId = ref('')
  const picked = ref(new Set<string>())
  const initialIds = ref<string[]>()
  const attempt = ref(0)
  const saving = ref(false)
  const loadError = ref<string | null>(null)
  const loading = computed(() => !initialIds.value && !loadError.value)

  const byId = computed(() => new Map(enrollments.value.map((e) => [e.id, e])))
  const classrooms = computed(() =>
    [
      ...new Map(
        enrollments.value.map((e) => [
          e.classroomId,
          { id: e.classroomId, code: e.classroom?.displayName ?? '-' },
        ]),
      ).values(),
    ].sort((a, b) => compareGrades(a.code, b.code)),
  )
  const classroomCode = (cid: string) =>
    classrooms.value.find((c) => c.id === cid)?.code ?? '-'
  const nameOf = (e: StudentEnrollment | undefined) =>
    e?.student?.user?.profile?.name ?? '-'

  const members = computed(() =>
    [...memberIds.value]
      .map((eid) => byId.value.get(eid))
      .filter((e): e is StudentEnrollment => Boolean(e))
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
        (e) =>
          e.classroomId === classroomId.value && !memberIds.value.has(e.id),
      )
      .sort((a, b) => nameOf(a).localeCompare(nameOf(b), 'id')),
  )

  watch(
    [
      options.open,
      () => options.item.value?.id,
      options.semesterId,
      canReadEnrollments,
      attempt,
    ],
    async ([isOpen, clubId, semesterId, allowed], _, onCleanup) => {
      initialIds.value = undefined
      loadError.value = null
      classroomId.value = ''
      picked.value.clear()
      memberIds.value.clear()
      enrollments.value = []
      if (!isOpen || !clubId || !semesterId || !allowed) return
      let current = true
      onCleanup(() => {
        current = false
      })
      try {
        const [roster, enrolled] = await Promise.all([
          extracurricularApi.members(clubId, semesterId),
          studentEnrollmentApi.listAll({ semesterId }),
        ])
        if (!current) return
        initialIds.value = roster
        memberIds.value = new Set(roster)
        enrollments.value = enrolled
      } catch (error: unknown) {
        if (!current) return
        loadError.value = readServiceError(
          error,
          'Gagal memuat daftar anggota ekstrakurikuler.',
        )
      }
    },
    { immediate: true },
  )

  watch(classroomId, () => {
    picked.value = new Set()
  })

  function toggle(eid: string, checked: boolean) {
    const next = new Set(picked.value)
    if (checked) next.add(eid)
    else next.delete(eid)
    picked.value = next
  }

  function addPicked() {
    memberIds.value = new Set([...memberIds.value, ...picked.value])
    picked.value = new Set()
  }

  function removeMember(eid: string) {
    const next = new Set(memberIds.value)
    next.delete(eid)
    memberIds.value = next
  }

  async function save() {
    const current = options.item.value
    if (
      !current ||
      !initialIds.value ||
      saving.value ||
      !canReadEnrollments.value
    )
      return
    saving.value = true
    try {
      await extracurricularApi.saveMembers(
        current.id,
        options.semesterId.value,
        [...memberIds.value],
        initialIds.value,
      )
      toast.success('Anggota disimpan.')
      options.onSaved()
      options.open.value = false
    } catch (error: unknown) {
      toast.error(readServiceError(error, 'Gagal menyimpan anggota.'))
    } finally {
      saving.value = false
    }
  }

  return {
    canReadEnrollments,
    classroomId,
    classrooms,
    candidates,
    members,
    picked,
    loading,
    saving,
    loadError,
    retry: () => {
      attempt.value++
    },
    classroomCode,
    nameOf,
    toggle,
    addPicked,
    removeMember,
    save,
  }
}
