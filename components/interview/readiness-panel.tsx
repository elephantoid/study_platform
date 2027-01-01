import type { Readiness } from "@/lib/content/types";
import { Badge } from "@/components/ui/badge";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";

/**
 * 면접 준비도 (GET /api/mock/readiness, docs/API.md §6). 숫자는 서버가 센 그대로 보인다.
 * 영역 준비 = 답한 카드 ≥ minCards, 최근 점수 평균 ≥ threshold, windowDays 안에 끝낸 세션.
 */
export function ReadinessPanel({ readiness }: { readiness: Readiness }) {
  const { minCards, threshold, windowDays } = readiness;
  // AI 점수 게이트(결정 11)를 통과해 서버가 ai 로 세기 전까지는 자기평가 점수다.
  const selfBasis = readiness.basis !== "ai";
  return (
    <Card data-testid="readiness-panel">
      <CardHeader className="flex flex-row flex-wrap items-center justify-between gap-2">
        <div className="flex flex-wrap items-center gap-2">
          <CardTitle className="text-base">면접 준비도</CardTitle>
          <Badge variant="outline" data-testid="readiness-basis">
            {selfBasis ? "자기평가 기준" : "AI 점수 기준"}
          </Badge>
        </div>
        <Badge variant={readiness.ready ? "success" : "warning"} data-testid="readiness-overall">
          {readiness.ready ? "모든 영역 준비 완료" : "준비 중"}
        </Badge>
      </CardHeader>
      <CardContent className="space-y-3">
        <p className="text-xs text-slate-600">
          영역마다 카드 {minCards}장 이상에 점수를 매기고, 카드별 최근 점수 평균이 {threshold.toFixed(1)} 이상이고, 최근 {windowDays}일 안에 끝낸 세션이
          있으면 준비 완료입니다.
          {selfBasis && " 점수는 자기평가이며, AI 면접관 채점이 검증을 통과하기 전까지 그대로 둡니다."}
        </p>
        <ul className="grid gap-2 sm:grid-cols-2 lg:grid-cols-3">
          {readiness.domains.map((d) => (
            <li key={d.id} data-testid={`readiness-${d.id}`} className="rounded-lg border border-slate-200 p-3">
              <div className="flex items-center justify-between gap-2">
                <span className="text-sm font-semibold text-slate-900">{d.name}</span>
                <Badge variant={d.ready ? "success" : "outline"}>{d.ready ? "✓ 준비" : "미달"}</Badge>
              </div>
              <dl className="mt-2 grid grid-cols-3 gap-1 text-xs text-slate-600">
                <div>
                  <dt>평균</dt>
                  <dd className="font-medium text-slate-900" data-testid={`readiness-${d.id}-score`}>
                    {d.score === null ? "—" : d.score.toFixed(2)}
                  </dd>
                </div>
                <div>
                  <dt>답한 카드</dt>
                  <dd className="font-medium text-slate-900">
                    {d.answeredCards}/{minCards}
                  </dd>
                </div>
                <div>
                  <dt>출제 가능</dt>
                  <dd className="font-medium text-slate-900">{d.poolCards}장</dd>
                </div>
              </dl>
              <p className="mt-1 text-[11px] text-slate-500">
                최근 세션 {d.lastFinishedAt ? `${d.lastFinishedAt.slice(0, 10)} (UTC)` : "없음"}
              </p>
            </li>
          ))}
        </ul>
      </CardContent>
    </Card>
  );
}
