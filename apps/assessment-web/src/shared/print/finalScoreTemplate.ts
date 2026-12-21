import type { components } from '@mts241alikhlash/assessment-api'
import { escapeHtml } from './escapeHtml'
import {
  PRINT_SERIF_FONT_FACE_CSS,
  PRINT_SERIF_FONT_FAMILY,
} from '@mts241alikhlash/web-shared/print/printFont'

type SubjectFinalScorePrintDto =
  components['schemas']['SubjectFinalScorePrintDto']
type FinalScoreStudentDto = components['schemas']['FinalScoreStudentDto']

const KOP_SURAT_IMG = '<img class="kop" src="/kop-surat.jpg" alt="">'

const PART_COLUMNS: readonly { key: 'sumatif' | 'sas'; label: string }[] = [
  { key: 'sumatif', label: 'Rerata Sumatif' },
  { key: 'sas', label: 'ASAS' },
]

function formatNumber(value: number | null | undefined): string {
  return value === null || value === undefined
    ? '-'
    : new Intl.NumberFormat('id-ID', { maximumFractionDigits: 2 }).format(value)
}

function infoCell(label: string, value: string): string {
  return `<td class="l">${label}</td><td class="s">:</td><td>${escapeHtml(value)}</td>`
}

export function visiblePartColumns(students: FinalScoreStudentDto[]) {
  return PART_COLUMNS.filter(({ key }) =>
    students.some(
      (student) => student[key] !== null && student[key] !== undefined,
    ),
  )
}

function completeText(student: FinalScoreStudentDto): string {
  if (student.isComplete === null || student.isComplete === undefined)
    return '-'
  return student.isComplete ? 'Tuntas' : 'Belum'
}

export function buildFinalScoreHtml(dto: SubjectFinalScorePrintDto): string {
  const { subject } = dto
  const students = [...subject.students].sort((a, b) =>
    (a.studentName ?? '').localeCompare(b.studentName ?? '', 'id'),
  )
  const types = visiblePartColumns(students)
  const hasManual = students.some(
    (s) => s.manualScore !== null && s.manualScore !== undefined,
  )
  const rows = students
    .map((student, index) => {
      const manualMark =
        student.manualScore !== null && student.manualScore !== undefined
          ? '*'
          : ''
      return `<tr>
        <td class="c">${index + 1}</td>
        <td class="c">${escapeHtml(student.studentNis ?? '-')}</td>
        <td class="name">${escapeHtml(student.studentName ?? '-')}</td>
        ${types.map(({ key }) => `<td class="c">${formatNumber(student[key])}</td>`).join('')}
        <td class="c b">${formatNumber(student.score)}${manualMark}</td>
        <td class="c">${escapeHtml(student.predicate ?? '-')}</td>
        <td class="c">${completeText(student)}</td>
      </tr>`
    })
    .join('')

  return `<!doctype html>
<html lang="id">
<head>
  <meta charset="utf-8">
  <title>Nilai Akhir ${escapeHtml(subject.name)}</title>
  <style>
    ${PRINT_SERIF_FONT_FACE_CSS}
    @page { size: A4 portrait; margin: 12mm 10mm; }
    body { font-family: ${PRINT_SERIF_FONT_FAMILY}; font-size: 10pt; margin: 0; color: #000; -webkit-print-color-adjust: exact; print-color-adjust: exact; }
    .kop { display: block; width: 100%; margin: 0 0 3mm; }
    h1 { font-size: 13pt; margin: 0 0 2px; text-align: center; }
    .info { table-layout: fixed; width: 100%; margin: 4px 0 8px; font-size: 10pt; }
    .info td { border: 0; padding: 1px 3px; }
    .info .l { width: 32mm; }
    .info .s { width: 3mm; padding: 1px 0; text-align: center; }
    .info td:nth-child(4) { width: 26mm; }
    table.data { box-sizing: border-box; width: calc(100% - 0.4mm); border-collapse: separate; border-spacing: 0; border-top: 0.35mm solid #000; border-left: 0.35mm solid #000; }
    thead { display: table-header-group; }
    tr { break-inside: avoid; }
    .data th, .data td { border-right: 0.35mm solid #000; border-bottom: 0.35mm solid #000; padding: 1.5px 4px; }
    .data th { background: #e6e6e6; font-weight: bold; text-align: center; -webkit-print-color-adjust: exact; print-color-adjust: exact; }
    .data td.c { text-align: center; }
    .b { font-weight: bold; }
    .note { margin-top: 6px; font-size: 9pt; }
  </style>
</head>
<body>
  ${KOP_SURAT_IMG}
  <h1>NILAI AKHIR</h1>
  <table class="info">
    <tr>${infoCell('Mata Pelajaran', subject.name)}${infoCell('Tahun Ajaran', dto.academicYearName)}</tr>
    <tr>${infoCell('Kelas', dto.className)}${infoCell('Semester', dto.semesterName)}</tr>
    <tr>${infoCell('KKTP', formatNumber(subject.passingScore))}<td></td><td></td><td></td></tr>
  </table>
  <table class="data">
    <thead><tr><th>No</th><th>NIS</th><th>Nama</th>${types.map((t) => `<th>${t.label}</th>`).join('')}<th>Nilai Akhir</th><th>Predikat</th><th>Ketuntasan</th></tr></thead>
    <tbody>${rows}</tbody>
  </table>
  ${hasManual ? '<p class="note">* Nilai akhir diubah.</p>' : ''}
</body>
</html>`
}
