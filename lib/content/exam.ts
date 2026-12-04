import "server-only";

import fs from "node:fs";
import path from "node:path";
import type { ExamSpec, RoleId } from "./types";

/**
 * 시험 구조(examSpec)의 정본은 pipeline/manifests/exams/<standard>.json 이다 (CONTRACT §3.2).
 * 서버 컴포넌트가 읽어 클라이언트에 props 로 넘긴다. 클라이언트 코드에 숫자를 하드코딩하지 않는다.
 */
const DIR = path.join(process.cwd(), "pipeline", "manifests", "exams");

export function examSpecs(): { standard: string; spec: ExamSpec }[] {
  if (!fs.existsSync(DIR)) return [];
  return fs
    .readdirSync(DIR)
    .filter((f) => f.endsWith(".json"))
    .sort()
    .flatMap((f) => {
      const m = JSON.parse(fs.readFileSync(path.join(DIR, f), "utf8")) as { standard?: string; examSpec?: ExamSpec };
      return m.standard && m.examSpec ? [{ standard: m.standard, spec: m.examSpec }] : [];
    });
}

/** 트랙(roleId)의 시험 구조. 기준이 여러 개면 가장 최신(이름순 마지막) 기준을 쓴다. */
export function examSpecForTrack(track: RoleId): ExamSpec | null {
  const found = examSpecs().filter((e) => e.spec.track === track);
  return found.length ? found[found.length - 1].spec : null;
}
