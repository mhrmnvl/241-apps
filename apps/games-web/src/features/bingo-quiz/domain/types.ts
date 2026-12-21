import { z } from 'zod'
import {
  choiceKeySchema,
  questionItemSchema,
} from '@/features/question-bank/domain/types'
import {
  gamePhaseSchema,
  teamStateSchema,
  timerPresetSchema,
} from '@/features/mystery-box/domain/types'

export const BINGO_GRID_SIZES = [3, 4] as const
export const bingoGridSizeSchema = z.union([z.literal(3), z.literal(4)])
export type BingoGridSize = z.infer<typeof bingoGridSizeSchema>

export const BINGO_WIN_MODES = ['FIRST_LINE', 'MOST_LINES'] as const
export const bingoWinModeSchema = z.enum(BINGO_WIN_MODES)
export type BingoWinMode = z.infer<typeof bingoWinModeSchema>

export const bingoCellSchema = z.object({
  index: z.number().int().min(0),
  number: z.number().int().positive(),
  ownerTeamId: z.string().nullable(),
  blocked: z.boolean(),
  question: questionItemSchema,
})

export type BingoCell = z.infer<typeof bingoCellSchema>

export const bingoConfigSchema = z.object({
  packId: z.string().min(1),
  packTitle: z.string().min(1),
  teams: z.array(z.string().min(1)).min(2).max(3),
  gridSize: bingoGridSizeSchema,
  winMode: bingoWinModeSchema,
  shuffleQuestions: z.boolean(),
  timerSeconds: timerPresetSchema,
})

export type BingoConfig = z.infer<typeof bingoConfigSchema>

export const bingoModalSchema = z
  .object({
    cellIndex: z.number().int().min(0),
    revealed: z.boolean(),
    selectedChoice: choiceKeySchema.nullable(),
    resolved: z.boolean(),
  })
  .nullable()

export type BingoModal = z.infer<typeof bingoModalSchema>

export const bingoCellSnapshotSchema = z.object({
  index: z.number().int().min(0),
  ownerTeamId: z.string().nullable(),
  blocked: z.boolean(),
})

export const bingoSnapshotSchema = z.object({
  teams: z.array(teamStateSchema).min(2).max(3),
  activeTeamIndex: z.number().int().min(0),
  cellStates: z.array(bingoCellSnapshotSchema).min(1),
  spareCursor: z.number().int().min(0),
  completedLines: z.array(z.string()),
  phase: gamePhaseSchema,
})

export type BingoSnapshot = z.infer<typeof bingoSnapshotSchema>

export const bingoSessionSchema = z.object({
  config: bingoConfigSchema,
  teams: z.array(teamStateSchema).min(2).max(3),
  activeTeamIndex: z.number().int().min(0),
  cells: z.array(bingoCellSchema).min(9),
  spareQuestions: z.array(questionItemSchema),
  spareCursor: z.number().int().min(0),
  completedLines: z.array(z.string()),
  activeModal: bingoModalSchema,
  phase: gamePhaseSchema,
  undoStack: z.array(bingoSnapshotSchema),
})

export type BingoSession = z.infer<typeof bingoSessionSchema>
