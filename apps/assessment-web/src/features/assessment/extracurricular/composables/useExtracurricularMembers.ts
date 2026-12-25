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
  const loading = ref(false)
  const saving = ref(false)
  const loadError = ref<string | null>(null)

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
    options.open,
    async (isOpen) => {
      const current = options.item.value
      if (!isOpen || !current) return
      classroomId.value = ''
      picked.value = new Set()
      loadError.value = null
      if (!canReadEnrollments.value) {
        enrollments.value = []
        memberIds.value = new Set()
        return
      }
      loading.value = true
      try {
        const [roster, enrolled] = await Promise.all([
          extracurricularApi.members(current.id, options.semesterId.value),
          studentEnrollmentApi.listAll({
            semesterId: options.semesterId.value,
          }),
        ])
        memberIds.value = new Set(roster)
        enrollments.value = enrolled
      } catch (error: unknown) {
        loadError.value = readServiceError(
          error,
          'Gagal memuat daftar anggota ekstrakurikuler.',
        )
      } finally {
        loading.value = false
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
    if (!current || !canReadEnrollments.value) return
    saving.value = true
    try {
      await extracurricularApi.saveMembers(
        current.id,
        options.semesterId.value,
        [...memberIds.value],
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
    classroomCode,
    nameOf,
    toggle,
    addPicked,
    removeMember,
    save,
  }
}
