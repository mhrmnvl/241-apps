<script setup lang="ts">
const PIECES = [
  {
    left: '6%',
    delay: '0s',
    duration: '4.2s',
    color: 'bg-amber-400',
    size: 'h-4 w-2.5',
  },
  {
    left: '14%',
    delay: '0.7s',
    duration: '3.8s',
    color: 'bg-sky-400',
    size: 'h-3 w-3',
  },
  {
    left: '23%',
    delay: '1.2s',
    duration: '4.6s',
    color: 'bg-rose-400',
    size: 'h-4 w-2',
  },
  {
    left: '34%',
    delay: '0.3s',
    duration: '3.9s',
    color: 'bg-emerald-400',
    size: 'h-3 w-3',
  },
  {
    left: '45%',
    delay: '1.5s',
    duration: '4.4s',
    color: 'bg-violet-400',
    size: 'h-4 w-2.5',
  },
  {
    left: '56%',
    delay: '0.4s',
    duration: '3.7s',
    color: 'bg-amber-300',
    size: 'h-3 w-2.5',
  },
  {
    left: '67%',
    delay: '1.1s',
    duration: '4.5s',
    color: 'bg-cyan-400',
    size: 'h-4 w-2',
  },
  {
    left: '78%',
    delay: '0.2s',
    duration: '4.0s',
    color: 'bg-pink-400',
    size: 'h-3 w-3',
  },
  {
    left: '88%',
    delay: '0.9s',
    duration: '4.3s',
    color: 'bg-lime-400',
    size: 'h-4 w-2.5',
  },
  {
    left: '94%',
    delay: '1.6s',
    duration: '3.6s',
    color: 'bg-indigo-400',
    size: 'h-3 w-2.5',
  },
] as const
</script>

<template>
  <div
    aria-hidden="true"
    class="pointer-events-none fixed inset-0 overflow-hidden"
  >
    <span
      v-for="(piece, idx) in PIECES"
      :key="idx"
      class="confetti-piece"
      :class="[piece.color, piece.size]"
      :style="{
        left: piece.left,
        animationDelay: piece.delay,
        animationDuration: piece.duration,
        '--confetti-dur': piece.duration,
      }"
    />
  </div>
</template>
