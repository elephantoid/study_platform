/**
 * 4지선다 풀이 결과의 브라우저 로컬 기록(이 기기·이 브라우저만). 대시보드의 과목별 최근 정답률과 과락선 표시에 쓴다.
 * 진도의 정본은 FSRS 복습 상태(서버 SQLite)이고, 이 기록은 화면 편의용이다. 저장소가 막혀 있으면 조용히 건너뛴다.
 */

const KEY = "eip.mcq.v1";

export type McqRecord = { correct: boolean; at: string };

/** 저장된 원문 문자열(없으면 ""). useSyncExternalStore 의 스냅샷이라 값이 같으면 같은 문자열을 돌려준다. */
export function rawMcqRecords(): string {
  try {
    return window.localStorage.getItem(KEY) ?? "";
  } catch {
    return "";
  }
}

export function parseMcqRecords(raw: string): Record<string, McqRecord> {
  try {
    const v = raw ? (JSON.parse(raw) as unknown) : {};
    return v && typeof v === "object" ? (v as Record<string, McqRecord>) : {};
  } catch {
    return {};
  }
}

export function readMcqRecords(): Record<string, McqRecord> {
  return parseMcqRecords(rawMcqRecords());
}

/** 다른 탭에서 바뀐 기록(storage 이벤트)과 이 탭의 기록을 함께 구독한다. */
export function subscribeMcqRecords(onChange: () => void): () => void {
  window.addEventListener("storage", onChange);
  window.addEventListener(LOCAL_EVENT, onChange);
  return () => {
    window.removeEventListener("storage", onChange);
    window.removeEventListener(LOCAL_EVENT, onChange);
  };
}

const LOCAL_EVENT = "eip-mcq-records";

export function recordMcqResult(cardId: string, correct: boolean): void {
  try {
    const all = readMcqRecords();
    all[cardId] = { correct, at: new Date().toISOString() };
    window.localStorage.setItem(KEY, JSON.stringify(all));
    window.dispatchEvent(new Event(LOCAL_EVENT));
  } catch {
    /* 사생활 보호 모드 등: 기록 없이 계속한다 */
  }
}
