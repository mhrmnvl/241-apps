import { escapeHtml } from '@mts241alikhlash/web-shared/utils/escape-html'
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import {
  kopBlock,
  numberLine,
  pageFooter,
  scoreUnits,
  type PrintedStudentDto,
  type RaporPrintDataDto,
} from './shared'

const REKAP_LEVELS = [
  [7, 'VII'],
  [8, 'VIII'],
  [9, 'IX'],
] as const

function rekapCells(student: PrintedStudentDto, subjectId: string): string {
  const scores = student.rekap?.[subjectId] ?? {}
  const cells = REKAP_LEVELS.flatMap(([level]) =>
    (['ganjil', 'genap'] as const).map((kind) => scores[`${level}-${kind}`]),
  )
  const filled = cells.filter((value): value is number => value !== undefined)
  const average = filled.length
    ? Math.round(filled.reduce((sum, value) => sum + value, 0) / filled.length)
    : null
  const body = cells
    .map(
      (value) =>
        `<td class="center">${value === undefined ? '' : Math.round(value)}</td>`,
    )
    .join('')
  return `${body}<td class="center">${average ?? ''}</td>`
}

function rekapTotal(student: PrintedStudentDto): number {
  return Object.values(student.rekap ?? {}).reduce((sum, scores) => {
    const values = Object.values(scores)
    if (values.length === 0) return sum
    return sum + Math.round(values.reduce((a, b) => a + b, 0) / values.length)
  }, 0)
}

function rekapRows(student: PrintedStudentDto): string {
  return scoreUnits(student)
    .map((unit) => {
      if (unit.label === null) {
        const [item] = unit.children
        return `<tr><td class="center">${unit.number}</td><td>${escapeHtml(item.subject.name)}</td>${rekapCells(student, item.subject.subjectId)}</tr>`
      }
      const rows = [
        `<tr><td class="center merged" rowspan="${unit.children.length + 1}">${unit.number}</td><td>${escapeHtml(unit.label)}</td><td></td><td></td><td></td><td></td><td></td><td></td><td></td></tr>`,
      ]
      unit.children.forEach((item, position) => {
        const letter = String.fromCharCode(97 + position)
        rows.push(
          `<tr><td class="indent"><div class="ln"><span class="lt">${letter}.</span><span>${escapeHtml(item.subject.name)}</span></div></td>${rekapCells(student, item.subject.subjectId)}</tr>`,
        )
      })
      return rows.join('')
    })
    .join('')
}

export function rekapPage(
  student: PrintedStudentDto,
  data: RaporPrintDataDto,
): string {
  const { settings } = data
  const place = escapeHtml(settings.printPlace ?? '……………')
  const date = settings.printDate
    ? formatDate(settings.printDate, 'long')
    : '……………………'
  const principal = data.signers.principal
  const levelHeads = REKAP_LEVELS.map(
    ([, label]) => `<th colspan="2">${label}</th>`,
  ).join('')
  const termHeads = REKAP_LEVELS.map(
    () => '<th>Ganjil</th><th>Genap</th>',
  ).join('')

  return `
    <section class="page nilai">
      ${kopBlock(student, data)}
      <h2 class="nilai-title">REKAP HASIL BELAJAR</h2>
      <table class="scores rapor">
        <colgroup><col style="width:6%"><col style="width:42%"><col span="6" style="width:7%"><col style="width:10%"></colgroup>
        <thead>
          <tr><th rowspan="2" colspan="2">Mata Pelajaran</th>${levelHeads}<th rowspan="2">Rata-rata</th></tr>
          <tr>${termHeads}</tr>
        </thead>
        <tbody>${rekapRows(student)}</tbody>
        <tfoot><tr><td colspan="8" class="right"><b>Jumlah</b></td><td class="center"><b>${rekapTotal(student)}</b></td></tr></tfoot>
      </table>
      <table class="sign two">
        <tr>
          <td></td>
          <td class="left"><span class="sign-box">${place}, ${date}<br>Kepala Madrasah<br><br><br><br><br><b>${principal.name ? escapeHtml(principal.name) : '&nbsp;'}</b><br>${numberLine(principal)}</span></td>
        </tr>
      </table>
      ${pageFooter(student, 1, false)}
    </section>`
}
