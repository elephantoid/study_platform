export function formatTimestamp(sec: number): string {
  const s = Math.max(0, Math.floor(sec));
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  const r = s % 60;
  const mm = String(m).padStart(2, "0");
  const ss = String(r).padStart(2, "0");
  return h > 0 ? `${h}:${mm}:${ss}` : `${mm}:${ss}`;
}

/** `?t=` 값을 0 ≤ t < durationSec 정수 초로 만든다. 음수·소수·숫자 아님은 0 또는 내림. */
export function parseStartSec(raw: string | null, durationSec: number): number {
  const n = Number(raw);
  if (!raw || !Number.isFinite(n) || n < 0) return 0;
  return Math.min(Math.floor(n), Math.max(0, durationSec - 1));
}

/**
 * RFC 3339 시각을 고정 UTC 오프셋(`+09:00`) 기준 "MM/DD HH:mm" 으로. 서버·브라우저 시간대와 무관해
 * 서버 렌더링과 하이드레이션 결과가 같다. 형식이 틀리면 원문을 돌려준다.
 */
export function formatDueAt(iso: string, utcOffset: string): string {
  const t = Date.parse(iso);
  const m = /^([+-])(\d{2}):(\d{2})$/.exec(utcOffset);
  if (!Number.isFinite(t) || !m) return iso;
  const offsetMin = (m[1] === "-" ? -1 : 1) * (Number(m[2]) * 60 + Number(m[3]));
  const d = new Date(t + offsetMin * 60_000);
  const p = (n: number) => String(n).padStart(2, "0");
  return `${p(d.getUTCMonth() + 1)}/${p(d.getUTCDate())} ${p(d.getUTCHours())}:${p(d.getUTCMinutes())}`;
}
