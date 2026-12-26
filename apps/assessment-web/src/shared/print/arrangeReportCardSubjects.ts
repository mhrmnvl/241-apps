export interface SubjectPlacement {
  parentLabel: string | null
  sortOrder: number
}

export interface ArrangeableSubject {
  subjectId: string
  name: string
}

export interface ArrangedEntry<T> {
  number: number
  parentLabel: string | null
  letter: string | null
  subject: T
}

const PAI = 'Pendidikan Agama Islam'
const LOCAL_SUBJECTS = 'Muatan Lokal'
const BOARDING_SUBJECTS = 'Mapel Kepesantrenan'
const UNPLACED_SORT_ORDER = Number.MAX_SAFE_INTEGER

const SUBJECT_STRUCTURE: readonly [string, string | null][] = [
  ["al-qur'an hadits", PAI],
  ['akidah akhlak', PAI],
  ['fikih', PAI],
  ['sejarah kebudayaan islam', PAI],
  ['bahasa arab', null],
  ['pendidikan pancasila dan kewarganegaraan', null],
  ['bahasa indonesia', null],
  ['matematika', null],
  ['ilmu pengetahuan alam', null],
  ['ilmu pengetahuan sosial', null],
  ['bahasa inggris', null],
  ['pendidikan jasmani, olahraga, dan kesehatan', null],
  ['informatika', null],
  ['seni dan budaya', null],
  ['prakarya', null],
  ['bahasa sunda', LOCAL_SUBJECTS],
  ['tahfidz', LOCAL_SUBJECTS],
]

function normalizeSubjectName(name: string): string {
  return name.trim().toLowerCase().replace('fiqih', 'fikih')
}

export function arrangeSubjects<T extends ArrangeableSubject>(
  subjects: T[],
  placements: Map<string, SubjectPlacement>,
): ArrangedEntry<T>[] {
  const sorted = subjects
    .map((subject) => ({
      parentLabel: placements.get(subject.subjectId)?.parentLabel ?? null,
      sortOrder:
        placements.get(subject.subjectId)?.sortOrder ?? UNPLACED_SORT_ORDER,
      subject,
    }))
    .sort(
      (a, b) =>
        a.sortOrder - b.sortOrder ||
        a.subject.name.localeCompare(b.subject.name, 'id'),
    )

  const blocks = new Map<string, typeof sorted>()
  for (const item of sorted) {
    const key = item.parentLabel ?? `subject:${item.subject.subjectId}`
    blocks.set(key, [...(blocks.get(key) ?? []), item])
  }

  return [...blocks.values()].flatMap((block, position) =>
    block.map((item, index) => ({
      number: position + 1,
      parentLabel: item.parentLabel,
      letter:
        item.parentLabel === null ? null : String.fromCharCode(97 + index),
      subject: item.subject,
    })),
  )
}

export function arrangeScoreSubjects<T extends ArrangeableSubject>(
  subjects: T[],
): ArrangedEntry<T>[] {
  const placements = new Map<string, SubjectPlacement>()
  for (const subject of subjects) {
    const position = SUBJECT_STRUCTURE.findIndex(
      ([name]) => name === normalizeSubjectName(subject.name),
    )
    placements.set(
      subject.subjectId,
      position >= 0
        ? { parentLabel: SUBJECT_STRUCTURE[position][1], sortOrder: position }
        : {
            parentLabel: BOARDING_SUBJECTS,
            sortOrder: SUBJECT_STRUCTURE.length,
          },
    )
  }
  return arrangeSubjects(subjects, placements)
}
