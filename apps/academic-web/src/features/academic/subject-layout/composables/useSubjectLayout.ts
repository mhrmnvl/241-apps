import { computed, onMounted, ref, toRaw, watch } from 'vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { gradeApi } from '@/features/academic/grade'
import { subjectApi } from '@/features/academic/subject'
import { subjectLayoutApi } from '../api/subjectLayoutApi'
import { buildLayoutRows, moveRow, toLayoutPayload } from '../layout/layoutRows'
import type { LayoutRow } from '../layout/layoutRows'

export interface GradeOption {
  id: string
  name: string
}

export function useSubjectLayout() {
  const { can } = useRoleGuard()
  const grades = ref<GradeOption[]>([])
  const gradeId = ref('')
  const subjects = ref<{ id: string; name: string }[]>([])
  const rows = ref<LayoutRow[]>([])
  const draftRows = ref<LayoutRow[] | null>(null)
  const editing = ref(false)
  const error = ref<string | null>(null)
  const saved = ref(false)
  const saving = ref(false)
  const canReadGrades = computed(() => can('classrooms.read'))
  const canUpdate = computed(() => can('subjects.update'))

  async function loadOptions() {
    error.value = null
    try {
      const [gradeList, subjectList] = await Promise.all([
        canReadGrades.value ? gradeApi.list() : Promise.resolve([]),
        can('subjects.read') ? subjectApi.list() : Promise.resolve([]),
      ])
      grades.value = [...gradeList]
        .sort((a, b) => a.level - b.level)
        .map((grade) => ({ id: grade.id, name: grade.name }))
      subjects.value = subjectList.map((subject) => ({
        id: subject.id,
        name: subject.name,
      }))
    } catch {
      error.value = 'Daftar kelas dan mata pelajaran tidak dapat dimuat.'
    }
  }

  async function loadLayout(id: string) {
    rows.value = []
    editing.value = false
    draftRows.value = null
    saved.value = false
    if (!id) return
    try {
      const entries = await subjectLayoutApi.get(id)
      rows.value = buildLayoutRows(subjects.value, entries)
    } catch {
      error.value = 'Susunan mapel tidak dapat dimuat.'
    }
  }

  function startEdit() {
    draftRows.value = structuredClone(toRaw(rows.value))
    editing.value = true
    saved.value = false
    error.value = null
  }

  function cancelEdit() {
    if (draftRows.value) rows.value = draftRows.value
    draftRows.value = null
    editing.value = false
  }

  async function save() {
    saving.value = true
    error.value = null
    saved.value = false
    try {
      await subjectLayoutApi.save(gradeId.value, toLayoutPayload(rows.value))
      draftRows.value = null
      editing.value = false
      saved.value = true
    } catch {
      error.value = 'Susunan gagal disimpan. Coba lagi.'
    } finally {
      saving.value = false
    }
  }

  function updateParent(index: number, value: string) {
    rows.value = rows.value.map((row, position) =>
      position === index ? { ...row, parentLabel: value } : row,
    )
  }

  function move(index: number, direction: -1 | 1) {
    rows.value = moveRow(rows.value, index, direction)
  }

  watch(gradeId, (id) => {
    void loadLayout(id)
  })

  onMounted(() => {
    void loadOptions()
  })

  return {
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
  }
}
