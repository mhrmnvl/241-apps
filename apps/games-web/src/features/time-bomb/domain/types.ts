import { z } from 'zod'
import { questionItemSchema } from '@/features/question-bank/domain/types'
import { teamStateSchema } from '@/features/mystery-box/domain/types'

export const BOMB_FUSE_PRESETS = [45, 60, 90, 120] as const

export const bombFusePresetSchema = z.union([
  z.literal(45),
  z.literal(60),
  z.literal(90),
  z.literal(120),
])

export type BombFusePreset = z.infer<typeof bombFusePresetSchema>

export const timeBombPhaseSchema = z.enum([
  'READY',
  'TICKING',
  'EXPLODED',
  'FINISHED',
])

export type TimeBombPhase = z.infer<typeof timeBombPhaseSchema>

export const timeBombConfigSchema = z.object({
  packId: z.string().min(1),
  packTitle: z.string().min(1),
  teams: z.array(z.string().min(1)).min(2).max(4),
  totalRounds: z.number().int().positive().nullable(),
  fuseSeconds: bombFusePresetSchema,
  secretFuse: z.boolean(),
  shuffleQuestions: z.boolean(),
  basePoints: z.number().int().positive(),
  bombPenalty: z.number().int().min(0),
})

export type TimeBombConfig = z.infer<typeof timeBombConfigSchema>

export const timeBombSnapshotSchema = z.object({
  teams: z.array(teamStateSchema).min(2).max(4),
  activeTeamIndex: z.number().int().min(0),
  currentRound: z.number().int().positive(),
  currentQuestionIndex: z.number().int().min(0),
  explodedTeamIndex: z.number().int().min(0).nullable(),
  phase: timeBombPhaseSchema,
})

export type TimeBombSnapshot = z.infer<typeof timeBombSnapshotSchema>

export const timeBombSessionSchema = z.object({
  config: timeBombConfigSchema,
  teams: z.array(teamStateSchema).min(2).max(4),
  activeTeamIndex: z.number().int().min(0),
  questions: z.array(questionItemSchema).min(1),
  currentQuestionIndex: z.number().int().min(0),
  revealed: z.boolean(),
  currentRound: z.number().int().positive(),
  explodedTeamIndex: z.number().int().min(0).nullable(),
  phase: timeBombPhaseSchema,
  undoStack: z.array(timeBombSnapshotSchema),
})

export type TimeBombSession = z.infer<typeof timeBombSessionSchema>
