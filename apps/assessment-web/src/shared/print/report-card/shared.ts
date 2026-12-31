import { escapeHtml } from '@mts241alikhlash/web-shared/utils/escape-html'
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import type { components } from '@mts241alikhlash/assessment-api'
import {
  arrangeSubjects,
  type ArrangedEntry,
} from '../arrangeReportCardSubjects'
import { dash } from '../dash'
import { numberToIndonesianWords } from '../numberToIndonesianWords'

export type ReportCardPrintDataDto =
  components['schemas']['ReportCardPrintDataDto']
export type PrintedStudentDto = components['schemas']['PrintedStudentDto']
export type SignerDto = components['schemas']['SignerDto']
export type ReportCardPrintPart = components['schemas']['ReportCardPrintPart']

export type ScoreVariant = 'scores' | 'report'

interface ScoreInput {
  subjectId: string
  name: string
  score: number | null
  description: string | null
  words: string | null
}

type ArrangedScore = ArrangedEntry<ScoreInput>

export interface ScoreUnit {
  number: number
  label: string | null
  children: ArrangedScore[]
  continued: boolean
  offset: number
}

export const LETTERHEAD_LOGO = '/madrasah-kop-logo.png'
export const COVER_LOGO = '/madrasah-cover-logo.png'

export function numberLine(signer: SignerDto): string {
  const num = signer.number?.trim()
  return num ? `NIP. ${escapeHtml(num)}` : 'NIP'
}

export function pageFooter(
  student: PrintedStudentDto,
  page: number,
  watermark = true,
): string {
  const mark =
    student.isDraft && watermark ? '<div class="draft-mark">DRAF</div>' : ''
  return `${mark}<footer class="report-footer">
        <span>${escapeHtml(student.classCode)} _ ${escapeHtml(student.studentName)} _ ${escapeHtml(student.studentNisn ?? student.studentNis)}</span>
        <span>Halaman <b>${page}</b></span>
      </footer>`
}

export function signBlock(data: ReportCardPrintDataDto): string {
  const { settings } = data
  const place = escapeHtml(settings.printPlace ?? '……………')
  const date = settings.printDate
    ? formatDate(settings.printDate, 'long')
    : '……………………'
  const principal = data.signers.principal
  return `<table class="sign two">
        <tr>
          <td class="left"><span class="sign-box">&nbsp;<br>Orang Tua/Wali Siswa<br><br><br><br><br><span class="sign-line"></span></span></td>
          <td class="right"><span class="sign-box">${place}, ${date}<br>Wali Kelas<br><br><br><br><br><b>${escapeHtml(data.signers.homeroom.name ?? '')}</b><br>${numberLine(data.signers.homeroom)}</span></td>
        </tr>
      </table>
      <table class="sign one">
        <tr>
          <td class="center"><span class="sign-box">Mengetahui,<br>Kepala Madrasah<br><br><br><br><br><b>${principal.name ? escapeHtml(principal.name) : '&nbsp;'}</b><br>${numberLine(principal)}</span></td>
        </tr>
      </table>`
}

export function schoolNameLines(name: string | null | undefined): string[] {
  if (!name) return []
  return name
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter((line) => line !== '')
}

export function kopBlock(
  student: PrintedStudentDto,
  data: ReportCardPrintDataDto,
  withLabels = true,
): string {
  const schoolHtml = schoolNameLines(data.school.name)
    .map(
      (line) => `<div class="school">${escapeHtml(line.toUpperCase())}</div>`,
    )
    .join('')
  return `
    <div class="kopblock">
      <header class="kop">
        <img src="${LETTERHEAD_LOGO}" alt="">
        <div>
          ${schoolHtml}
          ${data.school.addressLines.map((line) => `<div class="address">${escapeHtml(line)}</div>`).join('')}
        </div>
      </header>
      ${
        withLabels
          ? `<table class="identity">
        <tr><td class="label">Nama</td><td>:</td><td>${escapeHtml(student.studentName)}</td>
            <td class="label2">Kelas</td><td>:</td><td>${escapeHtml(student.classCode)}</td></tr>
        <tr><td class="label">NIS</td><td>:</td><td>${dash(student.studentNis)}</td>
            <td class="label2">Semester</td><td>:</td><td>${escapeHtml(student.semesterName)}</td></tr>
        <tr><td class="label">NISN</td><td>:</td><td>${dash(student.studentNisn)}</td>
            <td class="label2">Tahun Ajaran</td><td>:</td><td>${escapeHtml(student.academicYearName)}</td></tr>
      </table>`
          : ''
      }
    </div>`
}

export function scoreUnits(
  student: PrintedStudentDto,
  data: ReportCardPrintDataDto,
): ScoreUnit[] {
  const subjects: ScoreInput[] = [
    ...student.subjects.map(({ subject }) => ({
      subjectId: subject.subjectId,
      name: subject.name,
      score: subject.score,
      description: subject.predicateLabel,
      words: subject.words,
    })),
    ...student.unscoredSubjects.map((subject) => ({
      subjectId: subject.subjectId,
      name: subject.name,
      score: null,
      description: null,
      words: null,
    })),
  ]
  const entries = arrangeSubjects(subjects, data.subjectPlacements)
  const units: ScoreUnit[] = []
  for (let index = 0; index < entries.length; index += 1) {
    const entry = entries[index]
    let end = index
    if (entry.parentLabel !== null) {
      while (
        end + 1 < entries.length &&
        entries[end + 1].parentLabel === entry.parentLabel
      ) {
        end += 1
      }
    }
    units.push({
      number: entry.number,
      label: entry.parentLabel,
      children: entries.slice(index, end + 1),
      continued: false,
      offset: 0,
    })
    index = end
  }
  return units
}

function scoreCells(item: ArrangedScore, variant: ScoreVariant): string {
  const { score, description, words } = item.subject
  if (score === null) return '<td></td><td></td>'
  if (variant === 'report') {
    return `<td class="center">${Math.round(score)}</td><td class="cap">${description ? escapeHtml(description) : ''}</td>`
  }
  const spelled =
    words && words.trim().length > 0
      ? words
      : numberToIndonesianWords(Math.round(score))
  return `<td class="center">${Math.round(score)}</td><td>${escapeHtml(spelled)}</td>`
}

export function renderUnit(unit: ScoreUnit, variant: ScoreVariant): string {
  if (unit.label === null) {
    const [item] = unit.children
    return `<tr><td class="center">${unit.number}</td><td>${escapeHtml(item.subject.name)}</td>${scoreCells(item, variant)}</tr>`
  }
  const rows = unit.continued
    ? []
    : [
        `<tr><td class="center merged" rowspan="${unit.children.length + 1}">${unit.number}</td><td>${escapeHtml(unit.label)}</td><td></td><td></td></tr>`,
      ]
  unit.children.forEach((item, position) => {
    const letter = String.fromCharCode(97 + unit.offset + position)
    const lead =
      unit.continued && position === 0
        ? `<td class="center merged" rowspan="${unit.children.length}"></td>`
        : ''
    rows.push(
      `<tr>${lead}<td class="indent"><div class="ln"><span class="lt">${letter}.</span><span>${escapeHtml(item.subject.name)}</span></div></td>${scoreCells(item, variant)}</tr>`,
    )
  })
  return rows.join('')
}

export function scoreRows(
  student: PrintedStudentDto,
  data: ReportCardPrintDataDto,
  variant: ScoreVariant = 'scores',
): string {
  return scoreUnits(student, data)
    .map((unit) => renderUnit(unit, variant))
    .join('')
}

export function scoreTable(
  rows: string,
  student: PrintedStudentDto,
  withTotal: boolean,
): string {
  return `<table class="scores report-scores">
        <colgroup><col style="width:6%"><col style="width:38%"><col style="width:10%"><col></colgroup>
        <thead>
          <tr><th colspan="2">Mata Pelajaran</th><th class="score-col">Nilai Akhir</th><th>Capaian Kompetensi</th></tr>
        </thead>
        ${rows}
        ${
          withTotal
            ? `<tfoot>
          <tr><td colspan="2" class="right"><b>Jumlah</b></td><td colspan="2" class="summary-val"><b>${Math.round(student.total)}</b></td></tr>
          <tr><td colspan="2" class="right"><b>Rata-rata</b></td><td colspan="2" class="summary-val"><b>${student.average === null || student.average === undefined ? '-' : student.average.toFixed(2)}</b></td></tr>
          <tr><td colspan="2" class="right"><b>Peringkat</b></td><td colspan="2" class="summary-val"><b>${student.rank === null || student.rank === undefined ? '-' : `${student.rank} dari ${student.classSize} siswa`}</b></td></tr>
        </tfoot>`
            : ''
        }
      </table>`
}
