import { escapeHtml } from '@mts241alikhlash/web-shared/utils/escape-html'
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import {
  kopBlock,
  numberLine,
  pageFooter,
  scoreRows,
  scoreUnits,
  type PrintedStudentDto,
  type ReportCardPrintDataDto,
} from './shared'

export function scoresPage(
  student: PrintedStudentDto,
  data: ReportCardPrintDataDto,
): string {
  const { settings } = data
  const place = escapeHtml(settings.printPlace ?? '……………')
  const date = settings.printDate
    ? formatDate(settings.printDate, 'long')
    : '……………………'
  const rows = scoreUnits(student, data).reduce(
    (sum, unit) => sum + unit.children.length + (unit.label === null ? 0 : 1),
    0,
  )
  const extra = Math.max(0, rows - 28)
  const pad = Math.max(0.6, 3.2 - extra * 0.4)
  const lift = Math.min(0.9, pad)
  const top = (pad + lift).toFixed(2)
  const bottom = (pad - lift).toFixed(2)

  return `
    <section class="page report" style="--row-top: ${top}px; --row-bottom: ${bottom}px">
      ${kopBlock(student, data)}
      <h2 class="report-title">CAPAIAN HASIL BELAJAR</h2>
      <table class="scores scores-table">
        <colgroup><col style="width:6%"><col style="width:42%"><col style="width:14%"><col></colgroup>
        <thead>
          <tr><th colspan="2" rowspan="2">Mata Pelajaran</th><th colspan="2">Nilai Akhir</th></tr>
          <tr><th class="score-col">Angka</th><th class="words-col">Huruf</th></tr>
        </thead>
        <tbody>${scoreRows(student, data)}</tbody>
        <tfoot>
          <tr><td colspan="2" class="right"><b>Jumlah</b></td><td colspan="2" class="center"><b>${Math.round(student.total)}</b></td></tr>
          <tr><td colspan="2" class="right"><b>Rata-rata</b></td><td colspan="2" class="center"><b>${student.average === null || student.average === undefined ? '-' : student.average.toFixed(2)}</b></td></tr>
          <tr><td colspan="2" class="right"><b>Peringkat</b></td><td colspan="2" class="center"><b>${student.rank === null || student.rank === undefined ? '-' : `${student.rank} dari ${student.classSize} siswa`}</b></td></tr>
        </tfoot>
      </table>
      <table class="sign">
        <tr>
          <td class="left"><span class="sign-box">Mengetahui,<br>Kepala Madrasah<br><br><br><br><br><b>${data.signers.principal.name ? escapeHtml(data.signers.principal.name) : '&nbsp;'}</b><br>${numberLine(data.signers.principal)}</span></td>
          <td></td>
          <td class="right"><span class="sign-box">${place}, ${date}<br>Wali Kelas<br><br><br><br><br><b>${escapeHtml(data.signers.homeroom.name ?? '')}</b><br>${numberLine(data.signers.homeroom)}</span></td>
        </tr>
      </table>
      ${pageFooter(student, 1)}
    </section>`
}
