// @vitest-environment happy-dom
import { mount, flushPromises } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import type { components } from '@mts241alikhlash/counseling-api'
import { counselingClient } from '@/shared/api/clients'
import CounselingLetterEvidenceAppendix from '../components/CounselingLetterEvidenceAppendix.vue'
import CounselingLetterPrintDocument from '../components/CounselingLetterPrintDocument.vue'

type LetterDetailDto = components['schemas']['LetterDetailDto']
type LetterAttachmentDto = components['schemas']['LetterAttachmentDto']

function createBaseLetter(
  overrides: Partial<LetterDetailDto> = {},
): LetterDetailDto {
  return {
    id: 'ltr-1',
    letterType: 'PARENT_SUMMONS',
    warningLevel: null,
    status: 'ISSUED',
    semesterId: 'sem-1',
    academicYearLabel: '2026/2027',
    letterYear: 2026,
    sequenceNumber: 12,
    letterNumber: '012/MTs-241/PO/XII/2026',
    letterDate: '2026-12-08',
    city: 'Garut',
    subject: 'Panggilan Orang Tua/Wali Siswa',
    attachmentLabel: '1 berkas',
    subjectKind: 'STUDENT',
    studentId: 'stu-1',
    studentUserId: 'usr-s1',
    studentNis: '241001',
    studentName: 'Ahmad Fauzi',
    classroomName: 'VIII-A',
    birthPlaceDate: 'Garut, 10 Mei 2012',
    parentName: 'Bapak Hasan',
    recipientName: 'Orang Tua/Wali Ahmad Fauzi',
    recipientAddress: 'Kp. Sukamaju, Garut',
    details: {
      type: 'PARENT_SUMMONS',
      meetingDate: '2026-12-10',
      meetingDay: 'Kamis',
      meetingTime: '09:00 WIB',
      meetingPlace: 'Ruang BK MTs Persis 241',
      purpose: 'Koordinasi pembinaan kedisiplinan siswa',
    },
    bodyText:
      'Paragraf pembuka resmi.\nParagraf kedua dengan teks <b>literal</b>.',
    incidentId: null,
    caseId: null,
    activityId: null,
    linkedIncident: null,
    linkedCase: null,
    linkedActivity: null,
    primarySignerId: 'sig-1',
    secondarySignerId: null,
    includeStudentSignature: false,
    includeParentSignature: false,
    useDigitalSignature: true,
    useDigitalStamp: true,
    letterhead: {
      academicYearCode: '26.27',
      accreditationBar: 'Terakreditasi A · NSM 121232050041',
      addressLines: 'Jl. Raya Al-Ikhlash No. 1\nGarut 44151',
      arabicInstitutionName: 'معهد الإخلاص الإسلامي',
      closingMottoArabic: 'والسلام عليكم ورحمة الله وبركاته',
      defaultCity: 'Garut',
      email: 'bk@mts241.sch.id',
      institutionCode: 'MTs-241',
      institutionTitle: 'MTS PERSIS 241 AL-IKHLASH',
      logoAttachmentId: 'att-logo',
      numberPattern: '{seq}/{inst}/{code}/{romanMonth}/{year}',
      phone: '0262-123456',
      stampAttachmentId: 'att-stamp',
    },
    signers: [
      {
        id: 'sig-1',
        name: 'H. Rahmat Hidayat, M.Pd.',
        nip: '197801012005011001',
        position: 'PRIMARY',
        roleSlot: 'PRINCIPAL',
        signatureAttachmentId: 'att-sig-1',
        title: 'Kepala Madrasah',
      },
    ],
    subjects: [],
    attachments: [],
    signedArchive: null,
    issuedAt: '2026-12-08T08:00:00Z',
    issuedById: 'usr-bk',
    issuedByName: 'Guru BK',
    voidedAt: null,
    voidedById: null,
    voidedByName: null,
    voidReason: null,
    notes: null,
    createdById: 'usr-bk',
    createdByName: 'Guru BK',
    updatedById: null,
    createdAt: '2026-12-08T07:00:00Z',
    updatedAt: '2026-12-08T08:00:00Z',
    ...overrides,
  }
}

describe('CounselingLetterPrintDocument & CounselingLetterEvidenceAppendix', () => {
  beforeEach(() => {
    vi.spyOn(URL, 'createObjectURL').mockImplementation(
      () => 'blob:mock-asset-url',
    )
    vi.spyOn(URL, 'revokeObjectURL').mockImplementation(() => undefined)
    vi.spyOn(counselingClient, 'GET').mockResolvedValue({
      data: new Blob(['mock'], { type: 'image/png' }),
      response: new Response(null, { status: 200 }),
    })
  })

  afterEach(() => {
    vi.restoreAllMocks()
  })

  it('renders PARENT_SUMMONS with letterhead, plain-text paragraphs without v-html, and schedule table', async () => {
    const wrapper = mount(CounselingLetterPrintDocument, {
      props: { letter: createBaseLetter() },
    })
    await flushPromises()

    const text = wrapper.text()
    expect(text).toContain('MTS PERSIS 241 AL-IKHLASH')
    expect(text).toContain('012/MTs-241/PO/XII/2026')
    expect(text).toContain('Ahmad Fauzi')
    expect(text).toContain('Kamis')
    expect(text).toContain('10 Desember 2026')
    expect(text).toContain('09:00 WIB')
    expect(text).toContain('Ruang BK MTs Persis 241')
    expect(text).toContain('Koordinasi pembinaan kedisiplinan siswa')
    expect(text).toContain('H. Rahmat Hidayat, M.Pd.')
    expect(text).toContain('والسلام عليكم ورحمة الله وبركاته')
    expect(text).toContain('Paragraf kedua dengan teks <b>literal</b>.')
    expect(wrapper.find('b').exists()).toBe(false)
    wrapper.unmount()
  })

  it('renders WARNING_LETTER SP 2 with warning level roman numeral, article, and escalation note', async () => {
    const wrapper = mount(CounselingLetterPrintDocument, {
      props: {
        letter: createBaseLetter({
          letterType: 'WARNING_LETTER',
          warningLevel: 2,
          subject: 'Surat Peringatan II',
          details: {
            type: 'WARNING_LETTER',
            warningLevel: 2,
            ethicsArticle: 'Pasal 14 Ayat 2',
            ethicsDescription: 'Meninggalkan asrama tanpa izin resmi',
            escalationNote: 'Pelanggaran lanjutan berujung SP III',
          },
        }),
      },
    })
    await flushPromises()

    const text = wrapper.text()
    expect(text).toContain('SP II')
    expect(text).toContain('Pasal 14 Ayat 2')
    expect(text).toContain('Meninggalkan asrama tanpa izin resmi')
    expect(text).toContain('Pelanggaran lanjutan berujung SP III')
    wrapper.unmount()
  })

  it('renders STATEMENT_LETTER with numbered commitments and student + parent signature blocks', async () => {
    const wrapper = mount(CounselingLetterPrintDocument, {
      props: {
        letter: createBaseLetter({
          letterType: 'STATEMENT_LETTER',
          subject: 'Surat Pernyataan Siswa',
          includeStudentSignature: true,
          includeParentSignature: true,
          parentName: 'Ibu Siti Aminah',
          details: {
            type: 'STATEMENT_LETTER',
            ethicsArticle: 'Pasal 8',
            ethicsDescription: 'Terlambat mengikuti shalat berjamaah',
            commitments: [
              'Hadir di masjid 10 menit sebelum adzan.',
              'Mengikuti seluruh kegiatan pembinaan asrama.',
            ],
            consequenceNote: 'Bersedia menerima sanksi sesuai aturan madrasah.',
          },
        }),
      },
    })
    await flushPromises()

    const text = wrapper.text()
    expect(text).toContain('Hadir di masjid 10 menit sebelum adzan.')
    expect(text).toContain('Mengikuti seluruh kegiatan pembinaan asrama.')
    expect(text).toContain('Bersedia menerima sanksi sesuai aturan madrasah.')
    expect(text).toContain('Ibu Siti Aminah')
    expect(
      wrapper.find('[data-testid="student-signature-block"]').exists(),
    ).toBe(true)
    expect(
      wrapper.find('[data-testid="parent-signature-block"]').exists(),
    ).toBe(true)
    wrapper.unmount()
  })

  it('renders DISPENSATION single-person identity block when subjects.length === 1 and participant table when subjects.length > 1', async () => {
    const singleWrapper = mount(CounselingLetterPrintDocument, {
      props: {
        letter: createBaseLetter({
          letterType: 'DISPENSATION',
          subject: 'Dispensasi Lomba Olimpiade',
          subjects: [
            {
              id: 'sub-1',
              studentId: 'stu-1',
              studentUserId: 'usr-s1',
              studentNis: '241001',
              name: 'Ahmad Fauzi',
              classOrRole: 'VIII-A',
              institution: null,
              sortOrder: 0,
            },
          ],
          details: {
            type: 'DISPENSATION',
            activityName: 'Olimpiade Sains Nasional Tingkat Kabupaten',
            startDate: '2026-12-12',
            endDate: '2026-12-12',
            startTime: '08:00',
            endTime: '14:00',
            reason: 'Mengikuti seleksi tingkat kabupaten',
            roleInActivity: 'Peserta Bidang Matematika',
          },
        }),
      },
    })
    await flushPromises()

    expect(
      singleWrapper
        .find('[data-testid="dispensation-single-subject"]')
        .exists(),
    ).toBe(true)
    expect(
      singleWrapper
        .find('[data-testid="dispensation-subjects-table"]')
        .exists(),
    ).toBe(false)
    expect(singleWrapper.text()).toContain('Ahmad Fauzi')
    expect(singleWrapper.text()).toContain('Peserta Bidang Matematika')
    singleWrapper.unmount()

    const multiWrapper = mount(CounselingLetterPrintDocument, {
      props: {
        letter: createBaseLetter({
          letterType: 'DISPENSATION',
          subject: 'Dispensasi Rombongan Pelatihan',
          subjectKind: 'EXTERNAL_PERSON',
          studentId: null,
          studentName: null,
          subjects: [
            {
              id: 'sub-1',
              studentId: null,
              studentUserId: null,
              studentNis: null,
              name: 'Ustadz Ridwan',
              classOrRole: 'Pembina Pramuka',
              institution: 'Kwarran Garut',
              sortOrder: 0,
            },
            {
              id: 'sub-2',
              studentId: null,
              studentUserId: null,
              studentNis: null,
              name: 'Ustadzah Halimah',
              classOrRole: 'Pendamping',
              institution: 'MTs Persis 241',
              sortOrder: 1,
            },
          ],
          details: {
            type: 'DISPENSATION',
            activityName: 'Jambore Daerah',
            startDate: '2026-12-15',
            endDate: '2026-12-17',
            startTime: null,
            endTime: null,
            reason: 'Bertugas sebagai pembina dan pendamping kontingen',
            roleInActivity: null,
          },
        }),
      },
    })
    await flushPromises()

    expect(
      multiWrapper.find('[data-testid="dispensation-single-subject"]').exists(),
    ).toBe(false)
    const table = multiWrapper.find(
      '[data-testid="dispensation-subjects-table"]',
    )
    expect(table.exists()).toBe(true)
    expect(table.text()).toContain('Ustadz Ridwan')
    expect(table.text()).toContain('Pembina Pramuka')
    expect(table.text()).toContain('Ustadzah Halimah')
    expect(table.text()).toContain('MTs Persis 241')
    multiWrapper.unmount()
  })

  it('renders ATTENDANCE_NOTICE with attendance percentage and sick/excused/absent day counts', async () => {
    const wrapper = mount(CounselingLetterPrintDocument, {
      props: {
        letter: createBaseLetter({
          letterType: 'ATTENDANCE_NOTICE',
          subject: 'Pemberitahuan Kehadiran Siswa',
          details: {
            type: 'ATTENDANCE_NOTICE',
            periodLabel: 'Bulan November 2026',
            academicYearLabel: '2026/2027',
            attendancePercent: 78,
            sickDays: 2,
            excusedDays: 1,
            absentDays: 4,
          },
        }),
      },
    })
    await flushPromises()

    const text = wrapper.text()
    expect(text).toContain('Bulan November 2026')
    expect(text).toContain('78%')
    expect(text).toContain('2')
    expect(text).toContain('1')
    expect(text).toContain('4')
    wrapper.unmount()
  })

  it('renders CounselingLetterEvidenceAppendix only for includeInPrint attachments with inline images and non-image table', async () => {
    const attachments: LetterAttachmentDto[] = [
      {
        id: 'la-1',
        letterId: 'ltr-1',
        sourceIncidentEvidenceId: 'ev-1',
        label: 'Foto Bukti Gerbang',
        includeInPrint: true,
        sortOrder: 1,
        createdAt: '2026-12-08T07:00:00Z',
        attachment: {
          id: 'att-img',
          originalName: 'gerbang.jpg',
          mimeType: 'image/jpeg',
          sizeBytes: 20480,
          ownerModule: 'INCIDENT',
          createdAt: '2026-12-08T07:00:00Z',
        },
      },
      {
        id: 'la-2',
        letterId: 'ltr-1',
        sourceIncidentEvidenceId: null,
        label: 'Lampiran Dokumen PDF',
        includeInPrint: true,
        sortOrder: 2,
        createdAt: '2026-12-08T07:01:00Z',
        attachment: {
          id: 'att-pdf',
          originalName: 'kronologi.pdf',
          mimeType: 'application/pdf',
          sizeBytes: 40960,
          ownerModule: 'LETTER',
          createdAt: '2026-12-08T07:01:00Z',
        },
      },
      {
        id: 'la-3',
        letterId: 'ltr-1',
        sourceIncidentEvidenceId: null,
        label: 'Catatan Internal Tersembunyi',
        includeInPrint: false,
        sortOrder: 3,
        createdAt: '2026-12-08T07:02:00Z',
        attachment: {
          id: 'att-hidden',
          originalName: 'rahasia.png',
          mimeType: 'image/png',
          sizeBytes: 1024,
          ownerModule: 'LETTER',
          createdAt: '2026-12-08T07:02:00Z',
        },
      },
    ]

    const wrapper = mount(CounselingLetterEvidenceAppendix, {
      props: { attachments },
    })
    await flushPromises()

    const appendix = wrapper.find('[data-testid="letter-evidence-appendix"]')
    expect(appendix.exists()).toBe(true)
    expect(appendix.text()).toContain('Foto Bukti Gerbang')
    expect(appendix.text()).toContain('Lampiran Dokumen PDF')
    expect(appendix.text()).toContain('kronologi.pdf')
    expect(appendix.text()).not.toContain('Catatan Internal Tersembunyi')
    expect(appendix.text()).not.toContain('rahasia.png')
    expect(appendix.find('img').attributes('src')).toBe('blob:mock-asset-url')
    wrapper.unmount()

    const emptyWrapper = mount(CounselingLetterEvidenceAppendix, {
      props: { attachments: attachments.slice(2, 3) },
    })
    expect(
      emptyWrapper.find('[data-testid="letter-evidence-appendix"]').exists(),
    ).toBe(false)
    emptyWrapper.unmount()
  })

  it('shows on the letter which picture failed to load', async () => {
    vi.mocked(counselingClient.GET).mockRejectedValue(new Error('offline'))

    const wrapper = mount(CounselingLetterPrintDocument, {
      props: { letter: createBaseLetter() },
    })
    await flushPromises()

    expect(wrapper.text()).toContain('Stempel Madrasah gagal dimuat')
  })
})
