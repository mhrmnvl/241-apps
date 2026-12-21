import {
  Award,
  BookOpen,
  CalendarCheck,
  Compass,
  GraduationCap,
  Medal,
  Sparkles,
  Trophy,
} from '@lucide/vue'
import type { Component } from 'vue'
import { formatAverage } from '@/features/assessment/rapor/components/raporColumns'
import type {
  MyLearningSummaryDto,
  ReportCardDto,
} from '@/features/assessment/rapor/types'

export interface StudentKpiItem {
  key: string
  label: string
  value: string
  loading: boolean
  icon: Component
  iconClass: string
  routeName?: string
}

export function buildStudentKpis(input: {
  classroomLabel: string
  subjectCount: number
  latestRapor: ReportCardDto | null
  learning: MyLearningSummaryDto | null
  baseLoading: boolean
  scoresLoading: boolean
  raporsLoading: boolean
  learningLoading: boolean
  canReadScores: boolean
  canReadRapors: boolean
}): StudentKpiItem[] {
  const abs = input.learning?.absence
  const totalAbsence = abs
    ? abs.sickDays + abs.excusedDays + abs.absentDays
    : null
  const extraCount = input.learning?.extracurriculars.length ?? 0
  const cocurrCount = input.learning?.cocurriculars.length ?? 0
  const achCount = input.learning?.achievements.length ?? 0

  return [
    {
      key: 'classroom',
      label: 'Kelas',
      value: input.classroomLabel,
      loading: input.baseLoading,
      icon: GraduationCap,
      iconClass: 'bg-primary/10 text-primary',
    },
    {
      key: 'subjects',
      label: 'Mata Pelajaran',
      value: input.subjectCount > 0 ? String(input.subjectCount) : '-',
      loading: input.scoresLoading,
      icon: BookOpen,
      iconClass: 'bg-info/10 text-info',
      routeName: input.canReadScores ? 'my-scores' : undefined,
    },
    {
      key: 'average',
      label: 'Rata-rata Rapor',
      value: input.latestRapor ? formatAverage(input.latestRapor) : '-',
      loading: input.raporsLoading,
      icon: Award,
      iconClass: 'bg-success/10 text-success',
      routeName: input.canReadRapors ? 'my-rapor' : undefined,
    },
    {
      key: 'rank',
      label: 'Peringkat',
      value: input.latestRapor?.rank ? String(input.latestRapor.rank) : '-',
      loading: input.raporsLoading,
      icon: Trophy,
      iconClass: 'bg-warning/10 text-warning',
      routeName: input.canReadRapors ? 'my-rapor' : undefined,
    },
    {
      key: 'absence',
      label: 'Ketidakhadiran',
      value: totalAbsence === null ? '-' : `${totalAbsence} hari`,
      loading: input.learningLoading,
      icon: CalendarCheck,
      iconClass: 'bg-warning/10 text-warning',
      routeName: input.canReadScores ? 'my-absence' : undefined,
    },
    {
      key: 'extracurricular',
      label: 'Ekstrakurikuler',
      value: extraCount > 0 ? `${extraCount} kegiatan` : '-',
      loading: input.learningLoading,
      icon: Sparkles,
      iconClass: 'bg-info/10 text-info',
      routeName: input.canReadScores ? 'my-extracurricular' : undefined,
    },
    {
      key: 'cocurricular',
      label: 'Kokurikuler',
      value: cocurrCount > 0 ? `${cocurrCount} dimensi` : '-',
      loading: input.learningLoading,
      icon: Compass,
      iconClass: 'bg-primary/10 text-primary',
      routeName: input.canReadScores ? 'my-cocurricular' : undefined,
    },
    {
      key: 'achievements',
      label: 'Prestasi',
      value: achCount > 0 ? `${achCount} prestasi` : '-',
      loading: input.learningLoading,
      icon: Medal,
      iconClass: 'bg-success/10 text-success',
      routeName: input.canReadScores ? 'my-achievements' : undefined,
    },
  ]
}
