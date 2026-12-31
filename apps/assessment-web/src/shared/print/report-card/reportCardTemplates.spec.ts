import { describe, expect, it } from 'vitest'
import type { components } from '@mts241alikhlash/assessment-api'
import { buildReportCardHtml } from './index'

type ReportCardPrintDataDto = components['schemas']['ReportCardPrintDataDto']

const sampleData: ReportCardPrintDataDto = {
  classroomId: 'c1',
  semesterId: 's1',
  isEvenSemester: true,
  school: {
    name: 'MTs Persis 241 Al-Ikhlash',
    addressLines: ['Jl. Pendidikan No. 1', 'Bandung'],
  },
  settings: {
    printPlace: 'Bandung',
    printDate: '2026-12-19',
    conductScale: [],
  },
  signers: {
    principal: { name: 'Ust. Kepala', number: '12345', numberLabel: 'NIY' },
    homeroom: { name: 'Ust. Wali', number: '67890', numberLabel: 'NIY' },
  },
  subjectPlacements: [{ subjectId: 'sub1', parentLabel: null, sortOrder: 1 }],
  students: [
    {
      enrollmentId: 'e1',
      isDraft: true,
      studentName: 'Fulan bin Fulan',
      studentNis: '2026001',
      studentNisn: '0011223344',
      className: 'VII-A',
      classCode: '7A',
      semesterLabel: '1',
      semesterName: 'Ganjil',
      academicYearName: '2026/2027',
      phase: 'D',
      total: 85,
      average: 85,
      rank: 1,
      classSize: 30,
      homeroomNote: 'Tetap semangat belajar <tag>.',
      cocurricularNote: null,
      promotion: 'Naik ke kelas VIII',
      absence: { sickDays: 1, excusedDays: 0, absentDays: 0 },
      personalData: {
        birthPlace: 'Bandung',
        birthDate: '2013-05-10',
        gender: 'Laki-laki',
        religion: 'Islam',
        familyStatus: 'Anak Kandung',
        childOrder: 1,
        address: 'Jl. Melati',
        phone: '08123',
        previousSchool: 'SDN Rahasia Harus Disembunyikan',
        admittedGrade: 'VII',
        admittedAt: '2025-07-14',
        fatherName: 'Ayah',
        motherName: 'Ibu',
        parentAddress: 'Jl. Melati',
        fatherJob: 'Guru',
        motherJob: 'Ibu Rumah Tangga',
        guardianName: null,
        guardianJob: null,
        guardianAddress: null,
      },
      subjects: [
        {
          number: 1,
          parentLabel: null,
          letter: null,
          subject: {
            subjectId: 'sub1',
            name: 'Matematika',
            code: 'MTK',
            score: 85,
            letter: 'B',
            predicateLabel: 'Menunjukkan penguasaan baik.',
            words: 'delapan puluh lima',
            classAverage: 80,
          },
        },
      ],
      unscoredSubjects: [],
      extracurriculars: [
        {
          name: 'Pramuka',
          predicate: 'A',
          word: 'Istimewa sekali',
          description: 'Sangat aktif',
        },
      ],
      cocurriculars: [
        {
          dimension: 'Kemandirian',
          level: 'SB',
          predicate: 'sangat baik',
          description: 'Proyek P5',
        },
      ],
      personality: [
        {
          aspect: 'Ibadah',
          letter: 'A',
          word: 'Luar biasa',
          description: 'menjalankan shalat',
        },
      ],
      achievements: [
        {
          name: 'Olimpiade',
          level: 'Kabupaten',
          rank: 'Juara 1',
          field: 'IPA',
        },
      ],
      recap: {
        sub1: { '7-odd': 80, '7-even': 90 },
      },
    },
  ],
}

describe('buildReportCardHtml', () => {
  it('renders cover with cover logo asset and uppercase student name', () => {
    const html = buildReportCardHtml(sampleData, 'cover')
    expect(html).toContain('src="/madrasah-cover-logo.png"')
    expect(html).toContain('FULAN BIN FULAN')
    expect(html).not.toContain('DRAF')
  })

  it('renders identity without previousSchool row (Builder Call #5)', () => {
    const html = buildReportCardHtml(sampleData, 'identity')
    expect(html).toContain('src="/madrasah-kop-logo.png"')
    expect(html).toContain('IDENTITAS PESERTA DIDIK')
    expect(html).not.toContain('SDN Rahasia Harus Disembunyikan')
    expect(html).not.toContain('Asal Sekolah')
    expect(html).not.toContain('Sekolah Asal')
  })

  it('renders scores with Indonesian score words and DRAF watermark when draft', () => {
    const html = buildReportCardHtml(sampleData, 'scores')
    expect(html).toContain('delapan puluh lima')
    expect(html).toContain('DRAF')
    expect(html).toContain('1 dari 30 siswa')
  })

  it('renders report card with p1 and p2 sections, escaped notes, and zero inline scripts', () => {
    const html = buildReportCardHtml(sampleData, 'report')
    expect(html).toContain('class="page report p1"')
    expect(html).toContain('class="page report p2"')
    expect(html).toContain('TeXGyrePagella-Regular')
    expect(html).toContain('TeXGyrePagella-Italic')
    expect(html).toContain('@page { size: A4 portrait; margin: 0; }')
    expect(html).toContain('padding: 8mm 12mm;')
    expect(html).toContain('bottom: 8mm;')
    expect(html).toContain('Tetap semangat belajar &lt;tag&gt;.')
    expect(html).not.toContain('<script')
  })

  it('renders recap with VII/VIII/IX odd and even matrix and rounded average', () => {
    const html = buildReportCardHtml(sampleData, 'recap')
    expect(html).toContain('REKAP HASIL BELAJAR')
    expect(html).toContain('>80<')
    expect(html).toContain('>90<')
    expect(html).toContain('>85<')
  })

  it('prints the words of the response', () => {
    const html = buildReportCardHtml(sampleData, 'report')
    expect(html).toContain('<td class="center">Istimewa sekali</td>')
    expect(html).toContain('Luar biasa dalam menjalankan shalat')
  })

  it('escapes unmapped personality letter values to prevent HTML injection', () => {
    const payload: ReportCardPrintDataDto = structuredClone(sampleData)
    Object.assign(payload.students[0].personality[0], {
      letter: '<img src=x onerror=alert(1)>',
      word: null,
    })
    const html = buildReportCardHtml(payload, 'report')
    expect(html).not.toContain('<img src=x onerror=alert(1)>')
    expect(html).toContain('&lt;img src=x onerror=alert(1)&gt;')
  })

  it('splits multiline school name across uniform letterhead lines and prints school name bold on cover', () => {
    const payload: ReportCardPrintDataDto = structuredClone(sampleData)
    payload.school = {
      name: 'Madrasah Tsanawiyah\nPersis 241 Al-Ikhlash',
      addressLines: [
        'Kp. Sukamulya, RT. 002 RW. 008, Desa Bojongkunci',
        'Kecamatan Pameungpeuk, Kabupaten Bandung, Jawa Barat 40376',
      ],
    }

    const reportCard = buildReportCardHtml(payload, 'report')
    expect(reportCard).toContain(
      '<div class="school">MADRASAH TSANAWIYAH</div>',
    )
    expect(reportCard).toContain(
      '<div class="school">PERSIS 241 AL-IKHLASH</div>',
    )
    expect(reportCard).toContain('font-size: 14.5pt; line-height: 1.15;')
    expect(reportCard).toContain('align-items: center;')

    const cover = buildReportCardHtml(payload, 'cover')
    expect(cover).toContain(
      '<div class="cover-school-name">MADRASAH TSANAWIYAH</div>',
    )
    expect(cover).toContain(
      '<div class="cover-school-name">PERSIS 241 AL-IKHLASH</div>',
    )
    expect(cover).not.toContain('.cover-address:first-of-type')
  })

  it('draws top and left borders directly on score table cells instead of the outer table box', () => {
    const html = buildReportCardHtml(sampleData, 'report')
    expect(html).toContain(
      '.scores thead tr:first-child th { border-top: 0.35mm solid #000; }',
    )
    expect(html).toContain(
      '.scores thead tr:first-child th:first-child, .scores tbody tr td:first-child:not(.indent), .scores tfoot tr td:first-child { border-left: 0.35mm solid #000; }',
    )
    expect(html).not.toMatch(/\.scores \{[^}]*border-top:/)
    expect(html).not.toMatch(/\.scores \{[^}]*border-left:/)
  })

  it('signs identity with student admittedAt and falls back to settings.printDate', () => {
    const withAdmission = buildReportCardHtml(sampleData, 'identity')
    expect(withAdmission).toContain('<div>Bandung, 14 Juli 2025</div>')
    expect(withAdmission).not.toContain('<div>Bandung, 19 Desember 2026</div>')

    const withoutAdmission: ReportCardPrintDataDto = structuredClone(sampleData)
    if (withoutAdmission.students[0].personalData) {
      withoutAdmission.students[0].personalData.admittedAt = null
    }
    const fallback = buildReportCardHtml(withoutAdmission, 'identity')
    expect(fallback).toContain('<div>Bandung, 19 Desember 2026</div>')
  })

  it('renders Jumlah, Rata-rata, and Peringkat left-aligned in report card score table footer', () => {
    const html = buildReportCardHtml(sampleData, 'report')
    expect(html).toContain(
      '<tr><td colspan="2" class="right"><b>Jumlah</b></td><td colspan="2" class="summary-val"><b>85</b></td></tr>',
    )
    expect(html).toContain(
      '<tr><td colspan="2" class="right"><b>Rata-rata</b></td><td colspan="2" class="summary-val"><b>85.00</b></td></tr>',
    )
    expect(html).toContain(
      '<tr><td colspan="2" class="right"><b>Peringkat</b></td><td colspan="2" class="summary-val"><b>1 dari 30 siswa</b></td></tr>',
    )
  })

  it('renders centered Kepala Madrasah signature on report card with left-aligned sign-box and prints NIP only without dash when empty', () => {
    const payload: ReportCardPrintDataDto = structuredClone(sampleData)
    payload.signers = {
      principal: { name: 'Ust. Kepala', number: '12345', numberLabel: 'NIP' },
      homeroom: { name: 'Ust. Wali', number: null, numberLabel: 'NIP' },
    }
    const reportCard = buildReportCardHtml(payload, 'report')
    expect(reportCard).toContain(
      'Wali Kelas<br><br><br><br><br><b>Ust. Wali</b><br>NIP</span>',
    )
    expect(reportCard).toContain(
      '<table class="sign one">\n        <tr>\n          <td class="center"><span class="sign-box">Mengetahui,<br>Kepala Madrasah<br><br><br><br><br><b>Ust. Kepala</b><br>NIP. 12345</span></td>',
    )
    expect(reportCard).not.toContain('NUPTK')
    expect(reportCard).not.toContain('NIP. </span>')
    expect(reportCard).not.toContain('NIP -')
  })
})
