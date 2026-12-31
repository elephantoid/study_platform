/**
 * 모의면접 문항 타이머 (순수 함수). 시계는 바깥에서 받는다: 화면은 Date.now(), 테스트는 고정값.
 * 시간이 끝나면 답을 자동 공개한다(docs/INTERVIEW_RESEARCH.md §3.3). 기록하는 elapsedSec 는 서버 범위(0–86400)로 자른다.
 */

export const MAX_ELAPSED_SEC = 86_400;

/** 남은 밀리초. 0 아래로 내려가지 않는다. */
export function remainingMs(startedAt: number, limitSec: number, now: number): number {
  return Math.max(0, startedAt + limitSec * 1000 - now);
}

/** 시작부터 지금까지 초 (내림). 시계가 뒤로 가도 음수가 되지 않는다. */
export function elapsedSec(startedAt: number, now: number): number {
  return Math.min(MAX_ELAPSED_SEC, Math.max(0, Math.floor((now - startedAt) / 1000)));
}

/** "mm:ss" (60분 이상이면 "h:mm:ss"). 남은 1초 미만은 올려서 0:00 이 끝날 때만 보이게 한다. */
export function formatClock(ms: number): string {
  const total = Math.ceil(Math.max(0, ms) / 1000);
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  const s = total % 60;
  const pad = (n: number) => String(n).padStart(2, "0");
  return h > 0 ? `${h}:${pad(m)}:${pad(s)}` : `${pad(m)}:${pad(s)}`;
}
