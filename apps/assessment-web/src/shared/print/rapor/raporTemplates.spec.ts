import { describe, expect, it } from 'vitest'
import type { components } from '@mts241alikhlash/assessment-api'
import { buildRaporHtml } from './index'

type RaporPrintDataDto = components['schemas']['RaporPrintDataDto']

const sampleData: RaporPrintDataDto = {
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
      biodata: {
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
        { name: 'Pramuka', predicate: 'A', description: 'Sangat aktif' },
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
        { aspect: 'Ibadah', letter: 'A', description: 'menjalankan shalat' },
      ],
      achievements: [
        {
          name: 'Olimpiade',
          level: 'Kabupaten',
          rank: 'Juara 1',
          field: 'IPA',
        },
      ],
      rekap: {
        sub1: { '7-ganjil': 80, '7-genap': 90 },
      },
    },
  ],
}

describe('buildRaporHtml', () => {
  it('renders sampul with cover logo asset and uppercase student name', () => {
    const html = buildRaporHtml(sampleData, 'sampul')
    expect(html).toContain('src="/madrasah-cover-logo.png"')
    expect(html).toContain('FULAN BIN FULAN')
    expect(html).not.toContain('DRAF')
  })

  it('renders identitas without previousSchool row (Builder Call #5)', () => {
    const html = buildRaporHtml(sampleData, 'identitas')
    expect(html).toContain('src="/madrasah-kop-logo.png"')
    expect(html).toContain('IDENTITAS PESERTA DIDIK')
    expect(html).not.toContain('SDN Rahasia Harus Disembunyikan')
    expect(html).not.toContain('Asal Sekolah')
    expect(html).not.toContain('Sekolah Asal')
  })

  it('renders nilai with Indonesian score words and DRAF watermark when draft', () => {
    const html = buildRaporHtml(sampleData, 'nilai')
    expect(html).toContain('delapan puluh lima')
    expect(html).toContain('DRAF')
    expect(html).toContain('1 dari 30 siswa')
  })

  it('renders rapor with p1 and p2 sections, escaped notes, and zero inline scripts', () => {
    const html = buildRaporHtml(sampleData, 'rapor')
    expect(html).toContain('class="page nilai p1"')
    expect(html).toContain('class="page nilai p2"')
    expect(html).toContain("url('/fonts/TeXGyrePagella-Regular.woff2')")
    expect(html).toContain("url('/fonts/TeXGyrePagella-Italic.woff2')")
    expect(html).toContain('@page { size: A4 portrait; margin: 0; }')
    expect(html).toContain('padding: 8mm 12mm;')
    expect(html).toContain('bottom: 8mm;')
    expect(html).toContain('Tetap semangat belajar &lt;tag&gt;.')
    expect(html).not.toContain('<script')
  })

  it('renders rekap with VII/VIII/IX ganjil-genap matrix and rounded average', () => {
    const html = buildRaporHtml(sampleData, 'rekap')
    expect(html).toContain('REKAP HASIL BELAJAR')
    expect(html).toContain('>80<')
    expect(html).toContain('>90<')
    expect(html).toContain('>85<')
  })

  it('escapes unmapped personality letter values to prevent HTML injection', () => {
    const payload: RaporPrintDataDto = structuredClone(sampleData)
    Object.assign(payload.students[0].personality[0], {
      letter: '<img src=x onerror=alert(1)>',
    })
    const html = buildRaporHtml(payload, 'rapor')
    expect(html).not.toContain('<img src=x onerror=alert(1)>')
    expect(html).toContain('&lt;img src=x onerror=alert(1)&gt;')
  })
})
