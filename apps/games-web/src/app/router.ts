import { createRouter, createWebHistory } from 'vue-router'
import type { Router, RouterHistory } from 'vue-router'
import AppShell from '@/layouts/AppShell.vue'
import HubView from '@/features/hub/views/HubView.vue'

export function createGamesRouter(
  history: RouterHistory = createWebHistory(),
): Router {
  return createRouter({
    history,
    routes: [
      {
        path: '/',
        component: AppShell,
        children: [
          {
            path: '',
            name: 'hub',
            component: HubView,
          },
          {
            path: 'bank-soal',
            name: 'question-bank',
            component: () =>
              import('@/features/question-bank/views/PackListView.vue'),
          },
          {
            path: 'bank-soal/:packId',
            name: 'question-bank-editor',
            component: () =>
              import('@/features/question-bank/views/PackEditorView.vue'),
          },
          {
            path: 'main/kotak-bernomor',
            name: 'mystery-box-setup',
            component: () =>
              import('@/features/mystery-box/views/MysteryBoxSetupView.vue'),
          },
          {
            path: 'main/roda-putar',
            name: 'spin-wheel-setup',
            component: () =>
              import('@/features/spin-wheel/views/SpinWheelSetupView.vue'),
          },
          {
            path: 'main/bom-waktu',
            name: 'time-bomb-setup',
            component: () =>
              import('@/features/time-bomb/views/TimeBombSetupView.vue'),
          },
          {
            path: 'main/balap-roket',
            name: 'rocket-race-setup',
            component: () =>
              import('@/features/rocket-race/views/RocketRaceSetupView.vue'),
          },
          {
            path: 'main/tarik-tambang',
            name: 'tug-of-war-setup',
            component: () =>
              import('@/features/tug-of-war/views/TugOfWarSetupView.vue'),
          },
          {
            path: 'main/papan-poin',
            name: 'jeopardy-setup',
            component: () =>
              import('@/features/jeopardy/views/JeopardySetupView.vue'),
          },
          {
            path: 'main/bingo-strategi',
            name: 'bingo-setup',
            component: () =>
              import('@/features/bingo-quiz/views/BingoSetupView.vue'),
          },
        ],
      },
      {
        path: '/main/kotak-bernomor/papan',
        name: 'mystery-box-board',
        component: () =>
          import('@/features/mystery-box/kiosk/MysteryBoxBoardView.vue'),
      },
      {
        path: '/main/roda-putar/papan',
        name: 'spin-wheel-board',
        component: () =>
          import('@/features/spin-wheel/kiosk/SpinWheelBoardView.vue'),
      },
      {
        path: '/main/bom-waktu/papan',
        name: 'time-bomb-board',
        component: () =>
          import('@/features/time-bomb/kiosk/TimeBombBoardView.vue'),
      },
      {
        path: '/main/balap-roket/papan',
        name: 'rocket-race-board',
        component: () =>
          import('@/features/rocket-race/kiosk/RocketRaceBoardView.vue'),
      },
      {
        path: '/main/tarik-tambang/papan',
        name: 'tug-of-war-board',
        component: () =>
          import('@/features/tug-of-war/kiosk/TugOfWarBoardView.vue'),
      },
      {
        path: '/main/papan-poin/papan',
        name: 'jeopardy-board',
        component: () =>
          import('@/features/jeopardy/kiosk/JeopardyBoardView.vue'),
      },
      {
        path: '/main/bingo-strategi/papan',
        name: 'bingo-board',
        component: () =>
          import('@/features/bingo-quiz/kiosk/BingoBoardView.vue'),
      },
      {
        path: '/:pathMatch(.*)*',
        redirect: '/',
      },
    ],
  })
}
