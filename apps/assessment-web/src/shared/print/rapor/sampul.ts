import { escapeHtml } from '@mts241alikhlash/web-shared/utils/escape-html'
import { dash } from '../dash'
import {
  MADRASAH_COVER_LOGO,
  schoolNameLines,
  type PrintedStudentDto,
  type RaporPrintDataDto,
} from './shared'

function field(label: string, value: string): string {
  return `<div class="sampul-field"><div class="sampul-label">${label}</div><div class="sampul-value">${value}</div></div>`
}

export function sampulPage(
  student: PrintedStudentDto,
  data: RaporPrintDataDto,
): string {
  return `
    <section class="page nilai sampul">
      <div class="sampul-frame">
        <div class="sampul-inner">
          <div class="sampul-head">
            <div class="sampul-title">LAPORAN HASIL BELAJAR</div>
            <div class="sampul-sub">PESERTA DIDIK</div>
            <div class="sampul-rule"><span></span></div>
          </div>
          <img class="sampul-logo" src="${MADRASAH_COVER_LOGO}" alt="">
          <div class="sampul-student">
            <div class="sampul-label">Nama Peserta Didik</div>
            <div class="sampul-name">${escapeHtml(student.studentName.toUpperCase())}</div>
            <div class="sampul-ids">
              ${field('NIS', dash(student.studentNis))}
              ${field('NISN', dash(student.studentNisn))}
            </div>
          </div>
          <div class="sampul-school">
            <div class="sampul-rule sampul-rule-bottom"><span></span></div>
            ${schoolNameLines(data.school.name)
              .map(
                (line) =>
                  `<div class="sampul-school-name">${escapeHtml(line.toUpperCase())}</div>`,
              )
              .join('')}
            ${data.school.addressLines.map((line) => `<div class="sampul-address">${escapeHtml(line)}</div>`).join('')}
          </div>
        </div>
      </div>
    </section>`
}
