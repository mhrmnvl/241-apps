import { z } from 'zod'
import {
  choiceKeySchema,
  questionItemSchema,
} from '@/features/question-bank/domain/types'
import {
  boxOutcomeSchema,
  boxStatusSchema,
  gamePhaseSchema,
  teamStateSchema,
  timerPresetSchema,
} from '@/features/mystery-box/domain/types'

export const JEOPARDY_ROW_PRESETS = [3, 4, 5] as const

export const jeopardyCellSchema = z.object({
  id: z.string().min(1),
  rowIndex: z.number().int().min(0),
  points: z.number().int().positive(),
  isDailyDouble: z.boolean(),
  question: questionItemSchema,
  status: boxStatusSchema,
  outcome: boxOutcomeSchema.optional(),
})

export type JeopardyCell = z.infer<typeof jeopardyCellSchema>

export const jeopardyColumnSchema = z.object({
  id: z.string().min(1),
  title: z.string().min(1),
  cells: z.array(jeopardyCellSchema).min(1),
})

export type JeopardyColumn = z.infer<typeof jeopardyColumnSchema>

export const jeopardyConfigSchema = z.object({
  packIds: z.array(z.string().min(1)).min(1).max(5),
  title: z.string().min(1),
  teams: z.array(z.string().min(1)).min(2).max(4),
  rowsPerColumn: z.number().int().min(2).max(5),
  enableDailyDouble: z.boolean(),
  shuffleQuestions: z.boolean(),
  timerSeconds: timerPresetSchema,
})

export type JeopardyConfig = z.infer<typeof jeopardyConfigSchema>

export const jeopardyModalSchema = z
  .object({
    cellId: z.string().min(1),
    columnTitle: z.string().min(1),
    revealed: z.boolean(),
    selectedChoice: choiceKeySchema.nullable(),
    resolved: z.boolean(),
  })
  .nullable()

export type JeopardyModal = z.infer<typeof jeopardyModalSchema>

export const jeopardyCellSnapshotSchema = z.object({
  id: z.string().min(1),
  status: boxStatusSchema,
  outcome: boxOutcomeSchema.optional(),
})

export const jeopardySnapshotSchema = z.object({
  teams: z.array(teamStateSchema).min(2).max(4),
  activeTeamIndex: z.number().int().min(0),
  cellStates: z.array(jeopardyCellSnapshotSchema).min(1),
  phase: gamePhaseSchema,
})

export type JeopardySnapshot = z.infer<typeof jeopardySnapshotSchema>

export const jeopardySessionSchema = z.object({
  config: jeopardyConfigSchema,
  teams: z.array(teamStateSchema).min(2).max(4),
  activeTeamIndex: z.number().int().min(0),
  columns: z.array(jeopardyColumnSchema).min(1),
  activeModal: jeopardyModalSchema,
  phase: gamePhaseSchema,
  undoStack: z.array(jeopardySnapshotSchema),
})

export type JeopardySession = z.infer<typeof jeopardySessionSchema>
