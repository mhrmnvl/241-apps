import { escapeHtml } from '@mts241alikhlash/web-shared/utils/escape-html'
import { dash } from '../dash'
import {
  COVER_LOGO,
  schoolNameLines,
  type PrintedStudentDto,
  type ReportCardPrintDataDto,
} from './shared'

function field(label: string, value: string): string {
  return `<div class="cover-field"><div class="cover-label">${label}</div><div class="cover-value">${value}</div></div>`
}

export function coverPage(
  student: PrintedStudentDto,
  data: ReportCardPrintDataDto,
): string {
  return `
    <section class="page report cover">
      <div class="cover-frame">
        <div class="cover-inner">
          <div class="cover-head">
            <div class="cover-title">LAPORAN HASIL BELAJAR</div>
            <div class="cover-sub">PESERTA DIDIK</div>
            <div class="cover-rule"><span></span></div>
          </div>
          <img class="cover-logo" src="${COVER_LOGO}" alt="">
          <div class="cover-student">
            <div class="cover-label">Nama Peserta Didik</div>
            <div class="cover-name">${escapeHtml(student.studentName.toUpperCase())}</div>
            <div class="cover-ids">
              ${field('NIS', dash(student.studentNis))}
              ${field('NISN', dash(student.studentNisn))}
            </div>
          </div>
          <div class="cover-school">
            <div class="cover-rule cover-rule-bottom"><span></span></div>
            ${schoolNameLines(data.school.name)
              .map(
                (line) =>
                  `<div class="cover-school-name">${escapeHtml(line.toUpperCase())}</div>`,
              )
              .join('')}
            ${data.school.addressLines.map((line) => `<div class="cover-address">${escapeHtml(line)}</div>`).join('')}
          </div>
        </div>
      </div>
    </section>`
}
