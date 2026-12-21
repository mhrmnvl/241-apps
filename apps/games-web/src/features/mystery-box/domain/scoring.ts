import type { MysteryBoxSession, TeamRanking, TeamState } from './types'

export function awardActiveTeam(
  teams: TeamState[],
  activeTeamIndex: number,
  points: number,
): TeamState[] {
  return teams.map((team, idx) =>
    idx === activeTeamIndex ? { ...team, score: team.score + points } : team,
  )
}

export function resolveSurpriseTeams(
  session: MysteryBoxSession,
  surpriseKind: 'BONUS' | 'BOMB' | 'SWAP',
  targetTeamId?: string,
): TeamState[] | null {
  const activeTeam = session.teams[session.activeTeamIndex]
  if (!activeTeam) return null

  if (surpriseKind === 'BONUS') {
    return session.teams.map((t, idx) =>
      idx === session.activeTeamIndex
        ? { ...t, score: t.score + session.config.basePoints }
        : { ...t },
    )
  }

  if (surpriseKind === 'BOMB') {
    const penalty = Math.floor(session.config.basePoints / 2)
    return session.teams.map((t, idx) =>
      idx === session.activeTeamIndex
        ? { ...t, score: Math.max(0, t.score - penalty) }
        : { ...t },
    )
  }

  const fallbackTarget = session.teams.find(
    (_, idx) => idx !== session.activeTeamIndex,
  )
  const target = targetTeamId
    ? session.teams.find((t) => t.id === targetTeamId && t.id !== activeTeam.id)
    : session.teams.length === 2
      ? fallbackTarget
      : undefined
  if (!target) return null

  const activeScore = activeTeam.score
  const targetScore = target.score
  return session.teams.map((t) => {
    if (t.id === activeTeam.id) return { ...t, score: targetScore }
    if (t.id === target.id) return { ...t, score: activeScore }
    return { ...t }
  })
}

export function getTeamRankings(teams: TeamState[]): TeamRanking[] {
  const sorted = [...teams].sort((a, b) => b.score - a.score)
  const scoreCounts = new Map<number, number>()
  for (const team of sorted) {
    scoreCounts.set(team.score, (scoreCounts.get(team.score) ?? 0) + 1)
  }
  const rankings: TeamRanking[] = []
  let currentRank = 1
  sorted.forEach((team, idx) => {
    const prev = sorted[idx - 1]
    if (prev && prev.score > team.score) currentRank = idx + 1
    rankings.push({
      team,
      rank: currentRank,
      isTied: (scoreCounts.get(team.score) ?? 0) > 1,
    })
  })
  return rankings
}
