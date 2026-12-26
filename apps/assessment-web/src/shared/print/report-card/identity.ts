import { escapeHtml } from '@mts241alikhlash/web-shared/utils/escape-html'
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import {
  kopBlock,
  numberLine,
  pageFooter,
  type PrintedStudentDto,
  type ReportCardPrintDataDto,
} from './shared'

function textCell(value: string | number | null | undefined): string {
  return value === null || value === undefined || value === ''
    ? ''
    : escapeHtml(String(value))
}

function bioRow(
  label: string,
  value: string,
  sub = false,
  heading = false,
): string {
  return `<tr><td class="lbl${sub ? ' sub' : ''}">${label}</td><td class="col">${heading ? '' : ':'}</td><td>${value}</td></tr>`
}

export function identityPage(
  student: PrintedStudentDto,
  data: ReportCardPrintDataDto,
): string {
  const { settings } = data
  const bio = student.personalData
  const place = escapeHtml(settings.printPlace ?? '……………')
  const date = bio?.admittedAt
    ? formatDate(bio.admittedAt, 'long')
    : settings.printDate
      ? formatDate(settings.printDate, 'long')
      : '……………………'
  const principal = data.signers.principal
  const birth = bio?.birthPlace
    ? `${bio.birthPlace}${bio.birthDate ? `, ${formatDate(bio.birthDate, 'long')}` : ''}`
    : bio?.birthDate
      ? formatDate(bio.birthDate, 'long')
      : null

  const rows = [
    bioRow('Nama Peserta Didik', textCell(student.studentName)),
    bioRow('NIS', textCell(student.studentNis)),
    bioRow('NISN', textCell(student.studentNisn)),
    bioRow('Tempat, Tanggal Lahir', textCell(birth)),
    bioRow('Jenis Kelamin', textCell(bio?.gender)),
    bioRow('Agama', textCell(bio?.religion)),
    bioRow('Status dalam Keluarga', textCell(bio?.familyStatus)),
    bioRow('Anak ke', textCell(bio?.childOrder)),
    bioRow('Alamat Peserta Didik', textCell(bio?.address)),
    bioRow('Nomor Telepon Rumah/HP', textCell(bio?.phone)),
    bioRow('Diterima di sekolah ini', '', false, true),
    bioRow('a. Di kelas', textCell(bio?.admittedGrade), true),
    bioRow(
      'b. Pada tanggal',
      textCell(bio?.admittedAt ? formatDate(bio.admittedAt, 'long') : null),
      true,
    ),
    bioRow('Nama Orang Tua', '', false, true),
    bioRow('a. Ayah', textCell(bio?.fatherName), true),
    bioRow('b. Ibu', textCell(bio?.motherName), true),
    bioRow('Alamat Orang Tua', textCell(bio?.parentAddress)),
    bioRow('Pekerjaan Orang Tua', '', false, true),
    bioRow('a. Ayah', textCell(bio?.fatherJob), true),
    bioRow('b. Ibu', textCell(bio?.motherJob), true),
    bioRow('Nama Wali Siswa', textCell(bio?.guardianName)),
    bioRow('Pekerjaan Wali', textCell(bio?.guardianJob), true),
    bioRow('Alamat Wali Siswa', textCell(bio?.guardianAddress), true),
  ].join('')

  return `
    <section class="page report bio-page">
      ${kopBlock(student, data, false)}
      <h2 class="report-title">IDENTITAS PESERTA DIDIK</h2>
      <table class="bio">
        <colgroup><col style="width:34%"><col style="width:3%"><col></colgroup>
        <tbody>${rows}</tbody>
      </table>
      <div class="bio-sign">
        <div class="photo">Foto<br>3x4</div>
        <div class="bio-sign-text">
          <div>${place}, ${date}</div>
          <div>Kepala Madrasah</div>
          <div class="bio-gap"></div>
          <div><b>${principal.name ? escapeHtml(principal.name) : '&nbsp;'}</b></div>
          <div>${numberLine(principal)}</div>
        </div>
      </div>
      ${pageFooter(student, 1, false)}
    </section>`
}
