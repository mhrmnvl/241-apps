import {
  computed,
  inject,
  provide,
  ref,
  toValue,
  type ComputedRef,
  type InjectionKey,
  type MaybeRefOrGetter,
} from 'vue'
import { EXAM_TYPE_LABEL, type ExamType } from '@/features/exam-shared/examType'
import { examRoomApi } from '../api/examRoomApi'
import { semesterApi, type Semester } from '@/features/lookup/semester'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'

export const SCHOOL_SIGNERS = {
  principal: 'Abdul Mugni Lutfi, S.Pd.I',
  curriculum: 'Ahmad Aripin, S.Pd.I',
} as const

export interface CardHeader {
  title: string
  period: string
  school: string
}

export interface CardHeaderSource {
  type: ExamType
  semesterId: string
}

const ASSESSMENT_TITLES: Partial<Record<ExamType, string>> = {
  MIDTERM: 'Asesmen Sumatif Tengah Semester (ASTS)',
  FINAL: 'Asesmen Sumatif Akhir Semester (ASAS)',
}

const SEMESTER_TYPE_NAMES: Record<string, string> = {
  ODD: 'Ganjil',
  EVEN: 'Genap',
}

export function cardHeaderOf(
  source: CardHeaderSource | null,
  semester: Semester | null,
  school: string,
): CardHeader {
  const typeName = semester
    ? (SEMESTER_TYPE_NAMES[semester.type.name] ?? semester.type.name)
    : ''
  return {
    title: source
      ? (ASSESSMENT_TITLES[source.type] ?? EXAM_TYPE_LABEL[source.type])
      : '',
    period: semester
      ? `Semester ${typeName} Tahun Ajaran ${semester.academicYear.name}`
      : '',
    school,
  }
}

let semestersRequest: Promise<Semester[]> | null = null

function loadSemesters(): Promise<Semester[]> {
  semestersRequest ??= fetchAllPages((page, limit) =>
    semesterApi.getSemesters({ page, limit }),
  ).catch(() => {
    semestersRequest = null
    return []
  })
  return semestersRequest
}

let schoolNameRequest: Promise<string> | null = null

function loadSchoolName(): Promise<string> {
  schoolNameRequest ??= examRoomApi.getLetterhead().then(
    (school) => school.name,
    () => {
      schoolNameRequest = null
      return ''
    },
  )
  return schoolNameRequest
}

const CARD_HEADER_KEY: InjectionKey<ComputedRef<CardHeader>> =
  Symbol('cardHeader')

export function useCardHeaderFor(
  source: MaybeRefOrGetter<CardHeaderSource | null>,
): ComputedRef<CardHeader> {
  const semesters = ref<Semester[]>([])
  const school = ref('')
  void loadSemesters().then((list) => {
    semesters.value = list
  })
  void loadSchoolName().then((name) => {
    school.value = name
  })
  return computed(() => {
    const value = toValue(source)
    const semester =
      semesters.value.find((item) => item.id === value?.semesterId) ?? null
    return cardHeaderOf(value, semester, school.value)
  })
}

export function provideCardHeader(
  source: MaybeRefOrGetter<CardHeaderSource | null>,
): ComputedRef<CardHeader> {
  const header = useCardHeaderFor(source)
  provide(CARD_HEADER_KEY, header)
  return header
}

export function useCardHeader(): ComputedRef<CardHeader> {
  return inject(
    CARD_HEADER_KEY,
    () => computed(() => cardHeaderOf(null, null, '')),
    true,
  )
}
