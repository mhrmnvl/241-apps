export interface AttendanceStudent {
  studentId: string
  name: string | null
  classroomName: string | null
  participantNumber: string | null
}

export interface AttendancePairRow {
  odd: AttendanceStudent
  oddNumber: number
  even: AttendanceStudent | null
  evenNumber: number
}

export interface AttendancePage {
  students: AttendanceStudent[]
  isFirst: boolean
  showSignatures: boolean
  startNumber: number
}

const ROWS_PER_PAGE = 26
const SINGLE_PAGE_MAX = 36

export function paginateAttendanceStudents(
  students: AttendanceStudent[],
  paginate: boolean,
): AttendancePage[] {
  if (!paginate || students.length <= SINGLE_PAGE_MAX) {
    return [{ students, isFirst: true, showSignatures: true, startNumber: 1 }]
  }
  const chunks: AttendanceStudent[][] = []
  for (let start = 0; start < students.length; start += ROWS_PER_PAGE) {
    chunks.push(students.slice(start, start + ROWS_PER_PAGE))
  }
  if (chunks.length === 0) chunks.push([])
  if (chunks.length === 1) chunks.push([])
  return chunks.map((chunk, index) => ({
    students: chunk,
    isFirst: index === 0,
    showSignatures: index === chunks.length - 1,
    startNumber: index * ROWS_PER_PAGE + 1,
  }))
}

export function pairAttendanceRows(sheet: AttendancePage): AttendancePairRow[] {
  const rows: AttendancePairRow[] = []
  for (let index = 0; index < sheet.students.length; index += 2) {
    const base = sheet.startNumber + index
    rows.push({
      odd: sheet.students[index],
      oddNumber: base,
      even: sheet.students[index + 1] ?? null,
      evenNumber: base + 1,
    })
  }
  return rows
}
