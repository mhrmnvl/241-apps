<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import istiqraSymbol from '@/assets/istiqra-symbol.webp'
import { SebOutdatedError } from '@/shared/seb'
import ExamTokenCard from '../components/ExamTokenCard.vue'
import StudentBrandHero from '../components/StudentBrandHero.vue'
import { displayTitle } from '../logic/exam'
import {
  ExamApiError,
  studentExamService,
} from '../services/studentExamService'
import type { MyExam, StoredExamSession } from '../types'
import SebRequiredView from './SebRequiredView.vue'

const route = useRoute()
const router = useRouter()

const scheduleId = String(route.params.scheduleId ?? '')
const resumeSessionId =
  typeof route.query.resume === 'string' ? route.query.resume : null
const exam = ref<MyExam | null>(null)
const code = ref('')
const loading = ref(true)
const submitting = ref(false)
const error = ref<string | null>(null)
const sebRequired = ref(false)
const showSebGuide = ref(false)

const heroTitle = computed(() =>
  exam.value ? displayTitle(exam.value) : 'Masukkan token ujian',
)

onMounted(async () => {
  try {
    const exams = await studentExamService.listExams()
    exam.value = exams.find((row) => row.id === scheduleId) ?? null
    if (!exam.value) error.value = 'Ujian tidak ditemukan.'
  } catch (cause) {
    error.value = cause instanceof Error ? cause.message : 'Ujian gagal dimuat.'
  } finally {
    loading.value = false
  }
})

function readStoredSession(key: string): StoredExamSession | null {
  try {
    return JSON.parse(
      window.sessionStorage.getItem(key) ?? 'null',
    ) as StoredExamSession | null
  } catch {
    return null
  }
}

function storeSession(sessionId: string, fields: Partial<StoredExamSession>) {
  const key = `cbt:deadline:${sessionId}`
  const previous = readStoredSession(key)
  window.sessionStorage.setItem(key, JSON.stringify({ ...previous, ...fields }))
}

async function start() {
  if (code.value.trim().length === 0 || submitting.value) return
  submitting.value = true
  error.value = null
  try {
    if (resumeSessionId) {
      const resumed = await studentExamService.resume(
        resumeSessionId,
        code.value,
      )
      storeSession(resumeSessionId, {
        deadline: Date.parse(resumed.deadline),
        serverTime: Date.parse(resumed.serverTime),
        scheduleId,
      })
      await router.replace({
        name: 'student-exam-sheet',
        params: { sessionId: resumeSessionId },
      })
      return
    }
    const session = await studentExamService.startSession(
      scheduleId,
      code.value,
    )
    storeSession(session.sessionId, {
      deadline: session.deadline,
      serverTime: session.serverTime,
      scheduleId,
      examTitle: exam.value ? displayTitle(exam.value) : null,
      durationMinutes: exam.value?.durationMinutes ?? null,
      heartbeatIntervalMs: session.policy.heartbeatIntervalMs,
    })
    await router.replace({
      name: 'student-exam-sheet',
      params: { sessionId: session.sessionId },
    })
  } catch (cause) {
    if (cause instanceof SebOutdatedError) {
      error.value = 'Perbarui Safe Exam Browser ke versi terbaru.'
    } else {
      sebRequired.value =
        cause instanceof ExamApiError && cause.code === 'SEB_REQUIRED'
      error.value =
        cause instanceof Error ? cause.message : 'Ujian gagal dimulai.'
    }
  } finally {
    submitting.value = false
  }
}
</script>

<template>
  <SebRequiredView v-if="showSebGuide" />
  <div
    v-else
    class="flex min-h-0 flex-1 flex-col bg-background"
  >
    <StudentBrandHero
      class="md:hidden"
      eyebrow="Ujian digital"
      :title="heroTitle"
    />

    <div class="flex flex-1 flex-col items-center p-4 md:justify-center">
      <div class="relative w-full max-w-md">
        <img
          v-if="!loading"
          :src="istiqraSymbol"
          alt="Logo Istiqra"
          class="relative z-10 mx-auto -mt-10 size-18 rounded-full border border-border bg-card p-3 md:hidden"
        />
        <ExamTokenCard
          v-model:code="code"
          :exam="exam"
          :loading="loading"
          :submitting="submitting"
          :error="error"
          :resume-session-id="resumeSessionId"
          :seb-required="sebRequired"
          @start="start"
          @open-seb-guide="showSebGuide = true"
        />
      </div>
    </div>
  </div>
</template>
