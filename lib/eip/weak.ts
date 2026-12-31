/**
 * 약점 학습 규칙(순수 함수, 저장소·화면과 분리). 오답노트·세부항목별 정답률·약점 우선 간격 반복.
 * 화면(components/eip/weak-study.tsx)과 단위 테스트(tests/unit/weak.test.ts)가 함께 쓴다.
 *
 * 입력은 문항별 풀이 이력(이 브라우저의 기록, lib/eip/history.ts)과 문항 → 출제기준 세부항목 대응
 * (lib/eip/syllabus.ts)이다. 복습 일정의 정본은 여전히 서버 FSRS 이고, 여기는 시험 직전 약점 보강용
 * 출제 순서를 정한다. 시각(now)과 seed 를 인자로 받으므로 같은 입력이면 같은 결과다.
 */

import { rng } from "@/lib/eip/mock";

export type Attempt = { correct: boolean; at: string };
export type History = Record<string, Attempt[]>;

/** 문항 하나: id 와 걸린 세부항목(과목.주요항목.세부항목). 세부항목을 모르면 빈 배열. */
export type BankItem = { id: string; details: string[] };

const DAY = 86_400_000;

/**
 * 연속 정답 수에 따른 다음 출제 간격(일). 마지막이 오답이면 0 = 바로 다시 낸다.
 * 1·3·7·14·30 일은 Leitner 상자 간격을 시험 준비 기간(약 6주)에 맞춘 값이다.
 */
export const INTERVAL_DAYS = [0, 1, 3, 7, 14, 30] as const;

/** 오답노트에서 빠지려면 마지막 오답 뒤로 연속 이만큼 맞혀야 한다. */
export const CLEAR_STREAK = 2;

function sorted(attempts: Attempt[] | undefined): Attempt[] {
  return [...(attempts ?? [])].sort((a, b) => (a.at < b.at ? -1 : a.at > b.at ? 1 : 0));
}

/** 마지막부터 센 연속 정답 수. 기록이 없으면 null. */
export function streak(attempts: Attempt[] | undefined): number | null {
  const a = sorted(attempts);
  if (!a.length) return null;
  let n = 0;
  for (let i = a.length - 1; i >= 0 && a[i].correct; i--) n++;
  return n;
}

/** 다음 출제 시각(ms). 기록이 없으면 null(처음 보는 문항). */
export function dueAt(attempts: Attempt[] | undefined): number | null {
  const a = sorted(attempts);
  const s = streak(a);
  if (s === null) return null;
  const days = INTERVAL_DAYS[Math.min(s, INTERVAL_DAYS.length - 1)];
  return Date.parse(a[a.length - 1].at) + days * DAY;
}

export type WrongNoteEntry = { id: string; wrongCount: number; lastWrongAt: string; streak: number };

/** 오답노트: 한 번이라도 틀렸고, 그 뒤로 아직 CLEAR_STREAK 번 연속 맞히지 못한 문항. 최근에 틀린 순. */
export function wrongNote(history: History): WrongNoteEntry[] {
  const out: WrongNoteEntry[] = [];
  for (const [id, raw] of Object.entries(history)) {
    const a = sorted(raw);
    const wrong = a.filter((x) => !x.correct);
    const s = streak(a) ?? 0;
    if (wrong.length && s < CLEAR_STREAK) out.push({ id, wrongCount: wrong.length, lastWrongAt: wrong[wrong.length - 1].at, streak: s });
  }
  return out.sort((x, y) => (x.lastWrongAt < y.lastWrongAt ? 1 : x.lastWrongAt > y.lastWrongAt ? -1 : x.id < y.id ? -1 : 1));
}

export type DetailStat = {
  detail: string;
  /** 은행에 있는 이 세부항목 문항 수 */
  total: number;
  /** 한 번이라도 푼 문항 수 */
  answered: number;
  /** 마지막 풀이가 정답인 문항 수 */
  correct: number;
  /** correct / answered (푼 문항이 없으면 null) */
  rate: number | null;
  /** 라플라스 평활 (correct + 1) / (answered + 2). 순위용: 안 푼 세부항목은 0.5 로 본다 */
  smoothed: number;
};

/** 세부항목별 정답률(문항마다 마지막 결과 기준, 대시보드와 같은 기준). 약한 순(smoothed 오름차순). */
export function detailStats(bank: BankItem[], history: History): DetailStat[] {
  const acc = new Map<string, { total: number; answered: number; correct: number }>();
  for (const q of bank) {
    const a = sorted(history[q.id]);
    const last = a[a.length - 1];
    for (const d of new Set(q.details)) {
      const s = acc.get(d) ?? { total: 0, answered: 0, correct: 0 };
      s.total++;
      if (last) {
        s.answered++;
        if (last.correct) s.correct++;
      }
      acc.set(d, s);
    }
  }
  return [...acc.entries()]
    .map(([detail, s]) => ({ detail, ...s, rate: s.answered ? s.correct / s.answered : null, smoothed: (s.correct + 1) / (s.answered + 2) }))
    .sort((x, y) => x.smoothed - y.smoothed || (x.detail < y.detail ? -1 : 1));
}

export type QueueReason = "wrong" | "due" | "new";
export type QueueItem = { id: string; reason: QueueReason; weakness: number };

/**
 * 약점 우선 출제 순서. 세 묶음을 이 순서로 잇는다.
 *  1. wrong: 마지막 풀이가 오답인 문항 (바로 다시 낸다)
 *  2. due:   맞혔지만 간격(INTERVAL_DAYS)이 지나 다시 볼 때가 된 문항
 *  3. new:   아직 안 푼 문항
 * 간격이 아직 남은 문항은 내지 않는다. 묶음 안에서는 걸린 세부항목 중 가장 약한 것의 평활 정답률이
 * 낮은 문항이 먼저이고, 같으면 seed 로 섞은 순서를 따른다(같은 seed 면 같은 순서).
 */
export function weakQueue(bank: BankItem[], history: History, now: number, n: number, seed: number): QueueItem[] {
  const stats = new Map(detailStats(bank, history).map((s) => [s.detail, s.smoothed]));
  const next = rng(seed);
  const tiebreak = new Map([...bank].sort((a, b) => (a.id < b.id ? -1 : 1)).map((q) => [q.id, next()]));
  const rank: Record<QueueReason, number> = { wrong: 0, due: 1, new: 2 };
  const items: QueueItem[] = [];
  for (const q of bank) {
    const s = streak(history[q.id]);
    const due = dueAt(history[q.id]);
    const reason: QueueReason | null = s === null ? "new" : s === 0 ? "wrong" : due !== null && due <= now ? "due" : null;
    if (!reason) continue;
    const weakness = q.details.length ? Math.min(...q.details.map((d) => stats.get(d) ?? 0.5)) : 0.5;
    items.push({ id: q.id, reason, weakness });
  }
  return items
    .sort((a, b) => rank[a.reason] - rank[b.reason] || a.weakness - b.weakness || tiebreak.get(a.id)! - tiebreak.get(b.id)!)
    .slice(0, Math.max(0, n));
}
