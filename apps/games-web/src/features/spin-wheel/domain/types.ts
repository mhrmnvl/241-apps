import { z } from 'zod'
import {
  choiceKeySchema,
  questionItemSchema,
} from '@/features/question-bank/domain/types'
import {
  gamePhaseSchema,
  surpriseKindSchema,
  teamStateSchema,
  timerPresetSchema,
} from '@/features/mystery-box/domain/types'

export const WHEEL_SEGMENT_KINDS = [
  'QUESTION_1X',
  'QUESTION_2X',
  'QUESTION_3X',
  'REBUTAN',
  'BONUS',
  'BOMB',
  'SWAP',
] as const

export const wheelSegmentKindSchema = z.enum(WHEEL_SEGMENT_KINDS)
export type WheelSegmentKind = z.infer<typeof wheelSegmentKindSchema>

export interface WheelSegment {
  id: string
  kind: WheelSegmentKind
  label: string
  sublabel: string
  fill: string
  text: string
}

export const spinWheelConfigSchema = z.object({
  packId: z.string().min(1),
  packTitle: z.string().min(1),
  teams: z.array(z.string().min(1)).min(2).max(4),
  questionLimit: z.number().int().positive().nullable(),
  shuffleQuestions: z.boolean(),
  enableSurprises: z.boolean(),
  basePoints: z.number().int().positive(),
  timerSeconds: timerPresetSchema,
})

export type SpinWheelConfig = z.infer<typeof spinWheelConfigSchema>

export const spinWheelModalSchema = z
  .discriminatedUnion('kind', [
    z.object({
      kind: z.literal('QUESTION'),
      segmentKind: z.enum([
        'QUESTION_1X',
        'QUESTION_2X',
        'QUESTION_3X',
        'REBUTAN',
      ]),
      questionIndex: z.number().int().min(0),
      multiplier: z.number().int().positive(),
      revealed: z.boolean(),
      selectedChoice: choiceKeySchema.nullable(),
      resolved: z.boolean(),
      rebutanWinnerPending: z.boolean(),
    }),
    z.object({
      kind: z.literal('SURPRISE'),
      surpriseKind: surpriseKindSchema,
    }),
  ])
  .nullable()

export type SpinWheelModal = z.infer<typeof spinWheelModalSchema>

export const spinWheelSnapshotSchema = z.object({
  teams: z.array(teamStateSchema).min(2).max(4),
  activeTeamIndex: z.number().int().min(0),
  nextQuestionIndex: z.number().int().min(0),
  spinCount: z.number().int().min(0),
  phase: gamePhaseSchema,
})

export type SpinWheelSnapshot = z.infer<typeof spinWheelSnapshotSchema>

export const spinWheelSessionSchema = z.object({
  config: spinWheelConfigSchema,
  teams: z.array(teamStateSchema).min(2).max(4),
  activeTeamIndex: z.number().int().min(0),
  questions: z.array(questionItemSchema).min(1),
  nextQuestionIndex: z.number().int().min(0),
  spinCount: z.number().int().min(0),
  activeModal: spinWheelModalSchema,
  phase: gamePhaseSchema,
  undoStack: z.array(spinWheelSnapshotSchema),
})

export type SpinWheelSession = z.infer<typeof spinWheelSessionSchema>
