import type { Progress, Setup, Step } from '../types'

function progress(counts: Progress, noun: string) {
  const { source, target, missing } = counts
  const done = target > 0 && missing === 0
  const sentence = !target
    ? `Belum ada ${noun}.`
    : source
      ? `${source - missing} dari ${source} ${noun} sudah ada.`
      : `${target} ${noun} sudah ada.`
  return { done, sentence }
}

function curriculum(state: Setup) {
  const { curricula, curriculumSubjects, gradesWithoutCurriculum } = state
  const missing = []
  if (curricula.missing)
    missing.push(`${curricula.missing} kurikulum belum ada`)
  if (curriculumSubjects.missing)
    missing.push(`${curriculumSubjects.missing} mapel belum masuk kurikulum`)
  if (gradesWithoutCurriculum)
    missing.push(`${gradesWithoutCurriculum} tingkat belum punya kurikulum`)
  if (missing.length) return { done: false, sentence: missing.join(', ') + '.' }
  return progress(curriculumSubjects, 'mapel dalam kurikulum')
}

export function setupSteps(
  state: Setup,
  active: boolean,
  target: string,
  semesterId?: string,
): Step[] {
  const {
    semesters,
    classrooms,
    homeroomTeachers,
    teachingAssignments,
    schedules,
    enrollments,
  } = state
  const needsClasses = !semesters.target
    ? 'Buat semester dulu.'
    : !classrooms.target
      ? 'Salin kelas dulu.'
      : ''
  const needsAssignments =
    needsClasses ||
    (!teachingAssignments.target ? 'Salin penugasan mengajar dulu.' : '')
  const classes = '/academic/classroom?academicYearId=' + target
  const period = semesterId ? '?semesterId=' + semesterId : ''
  return [
    {
      title: 'Semester',
      ...progress(semesters, 'semester'),
      href: '/academic/semester',
    },
    {
      title: 'Kelas',
      ...progress(classrooms, 'kelas'),
      href: classes,
      part: 'CLASSROOMS',
      blocker: !classrooms.source ? 'Tidak ada kelas di tahun asal.' : '',
    },
    {
      title: 'Kurikulum',
      ...curriculum(state),
      href: '/academic/curriculum?academicYearId=' + target,
      part: 'CURRICULA',
      blocker: !state.curricula.source
        ? 'Tidak ada kurikulum di tahun asal.'
        : '',
    },
    {
      title: 'Siswa',
      done: Boolean(enrollments?.target),
      sentence: !enrollments
        ? 'Jumlah siswa belum diketahui.'
        : enrollments.target
          ? `${enrollments.target} siswa sudah ditempatkan. Tahun asal punya ${enrollments.source} siswa, termasuk yang lulus.`
          : 'Belum ada siswa.',
      href: '/academic/semester/promotion',
    },
    {
      title: 'Wali kelas',
      ...progress(homeroomTeachers, 'wali kelas'),
      href: classes,
      part: 'HOMEROOM_TEACHERS',
      blocker:
        needsClasses ||
        (!homeroomTeachers.source ? 'Tidak ada wali kelas di tahun asal.' : ''),
    },
    {
      title: 'Penugasan mengajar',
      ...progress(teachingAssignments, 'penugasan mengajar'),
      href: '/learning/teaching-assignment' + period,
      part: 'TEACHING_ASSIGNMENTS',
      blocker:
        needsClasses ||
        (!teachingAssignments.source
          ? 'Tidak ada penugasan di tahun asal.'
          : ''),
    },
    {
      title: 'Jadwal pelajaran',
      ...progress(schedules, 'jadwal'),
      href: '/learning/lesson' + period,
      part: 'SCHEDULES',
      blocker:
        needsAssignments ||
        (!schedules.source ? 'Tidak ada jadwal di tahun asal.' : ''),
    },
    {
      title: 'Aktifkan tahun ajaran',
      done: active,
      sentence: active
        ? 'Tahun ajaran sudah aktif.'
        : 'Tahun ajaran belum aktif.',
      href: '/academic/academic-year',
    },
  ]
}
