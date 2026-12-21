import { z } from 'zod'
import {
  choiceKeySchema,
  questionItemSchema,
} from '@/features/question-bank/domain/types'
import {
  gamePhaseSchema,
  timerPresetSchema,
} from '@/features/mystery-box/domain/types'

export const ROCKET_MODES = ['TURN', 'REBUTAN'] as const
export const rocketModeSchema = z.enum(ROCKET_MODES)
export type RocketMode = z.infer<typeof rocketModeSchema>

export const ROCKET_TARGET_PRESETS = [5, 7, 10] as const

export const rocketTeamSchema = z.object({
  id: z.string().min(1),
  name: z.string().min(1),
  steps: z.number().int().min(0),
  streak: z.number().int().min(0),
  colorIndex: z.number().int().min(0),
})

export type RocketTeam = z.infer<typeof rocketTeamSchema>

export const rocketRaceConfigSchema = z.object({
  packId: z.string().min(1),
  packTitle: z.string().min(1),
  teams: z.array(z.string().min(1)).min(2).max(4),
  mode: rocketModeSchema,
  targetSteps: z.number().int().positive(),
  turboStreak: z.boolean(),
  shuffleQuestions: z.boolean(),
  timerSeconds: timerPresetSchema,
})

export type RocketRaceConfig = z.infer<typeof rocketRaceConfigSchema>

export const rocketRaceSnapshotSchema = z.object({
  teams: z.array(rocketTeamSchema).min(2).max(4),
  activeTeamIndex: z.number().int().min(0),
  currentQuestionIndex: z.number().int().min(0),
  phase: gamePhaseSchema,
})

export type RocketRaceSnapshot = z.infer<typeof rocketRaceSnapshotSchema>

export const rocketRaceSessionSchema = z.object({
  config: rocketRaceConfigSchema,
  teams: z.array(rocketTeamSchema).min(2).max(4),
  activeTeamIndex: z.number().int().min(0),
  questions: z.array(questionItemSchema).min(1),
  currentQuestionIndex: z.number().int().min(0),
  revealed: z.boolean(),
  selectedChoice: choiceKeySchema.nullable(),
  resolved: z.boolean(),
  rebutanWinnerPending: z.boolean(),
  phase: gamePhaseSchema,
  undoStack: z.array(rocketRaceSnapshotSchema),
})

export type RocketRaceSession = z.infer<typeof rocketRaceSessionSchema>
