import { z } from 'zod'
import {
  choiceKeySchema,
  questionItemSchema,
} from '@/features/question-bank/domain/types'
import {
  gamePhaseSchema,
  timerPresetSchema,
} from '@/features/mystery-box/domain/types'

export const TUG_SIDES = ['LEFT', 'RIGHT'] as const
export const tugSideSchema = z.enum(TUG_SIDES)
export type TugSide = z.infer<typeof tugSideSchema>

export const TUG_MODES = ['REBUTAN', 'TURN'] as const
export const tugModeSchema = z.enum(TUG_MODES)
export type TugMode = z.infer<typeof tugModeSchema>

export const TUG_TARGET_PRESETS = [3, 4, 5] as const

export const tugOfWarConfigSchema = z.object({
  packId: z.string().min(1),
  packTitle: z.string().min(1),
  leftTeamName: z.string().min(1),
  rightTeamName: z.string().min(1),
  mode: tugModeSchema,
  targetPulls: z.number().int().positive(),
  shuffleQuestions: z.boolean(),
  timerSeconds: timerPresetSchema,
})

export type TugOfWarConfig = z.infer<typeof tugOfWarConfigSchema>

export const tugOfWarSnapshotSchema = z.object({
  ropePosition: z.number().int(),
  activeSide: tugSideSchema,
  currentQuestionIndex: z.number().int().min(0),
  phase: gamePhaseSchema,
})

export type TugOfWarSnapshot = z.infer<typeof tugOfWarSnapshotSchema>

export const tugOfWarSessionSchema = z.object({
  config: tugOfWarConfigSchema,
  ropePosition: z.number().int(),
  activeSide: tugSideSchema,
  questions: z.array(questionItemSchema).min(1),
  currentQuestionIndex: z.number().int().min(0),
  revealed: z.boolean(),
  selectedChoice: choiceKeySchema.nullable(),
  resolved: z.boolean(),
  rebutanPullPending: z.boolean(),
  phase: gamePhaseSchema,
  undoStack: z.array(tugOfWarSnapshotSchema),
})

export type TugOfWarSession = z.infer<typeof tugOfWarSessionSchema>
