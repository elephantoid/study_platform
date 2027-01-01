import Link from "next/link";
import { notFound } from "next/navigation";
import { connection } from "next/server";
import { AiInterviewer } from "@/components/interview/ai-interviewer";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { interviewRubric, openRubric } from "@/lib/content/load";
import { getCard } from "@/lib/content/source";
import { getAiStatus } from "@/lib/interview/ai-api";
import { mockApiUrl } from "@/lib/interview/api";
import { isValidCardId } from "@/lib/review/api";

export const metadata = { title: "AI 면접관 — AI Tech Study Platform" };

/**
 * AI 면접관 (docs/AI_INTERVIEWER.md §5.3, docs/API.md §8.3). 서술형 카드 하나를 두고 메인 질문 → 꼬리질문 → 채점.
 * 모델은 이 Mac 의 Ollama 다. 못 쓰면 숨기지 않고 자가평가(카드 화면)로 보낸다.
 * `?mock=<id>`: 모의면접 세션에서 왔다 (그 세션에 묶어 둔다).
 */
export default async function AiInterviewPage({
  params,
  searchParams,
}: {
  params: Promise<{ cardId: string }>;
  searchParams: Promise<{ mock?: string | string[] }>;
}) {
  await connection();
  const { cardId } = await params;
  if (!isValidCardId(cardId)) notFound();
  const card = await getCard(cardId);
  if (!card) notFound();
  const mockRaw = (await searchParams).mock;
  const mock = typeof mockRaw === "string" && /^[1-9]\d{0,15}$/.test(mockRaw) ? Number(mockRaw) : null;

  const rubric = openRubric(cardId) ?? interviewRubric(cardId);
  const gradable = card.type === "open" && rubric !== null && rubric.criteria.reduce((s, c) => s + Math.max(0, c.points), 0) === 10;
  const base = mockApiUrl();
  const status = base && gradable ? await getAiStatus(base).catch((e: unknown) => (console.error(e), null)) : null;
  // 숨은 테스트가 있는 자작 코딩 문제 (손코딩 B2). 외부 문제는 지문을 옮기지 않으므로 없다.
  const problems = (card.interview?.coding?.problems ?? []).flatMap((p) => (p.selfMade && p.slug ? [{ slug: p.slug, title: p.title }] : []));

  return (
    <div className="mx-auto max-w-3xl space-y-4">
      <header className="space-y-1">
        <p className="text-xs text-slate-500">
          <Link href="/interview" className="underline underline-offset-2">
            모의면접
          </Link>{" "}
          · AI 면접관
        </p>
        <h1 className="text-xl font-bold text-slate-900">AI 면접관</h1>
        <p className="text-sm text-slate-600">질문에 답하면 빈 곳을 찌르는 꼬리질문이 이어집니다. 끝나면 채점 기준별 점수와 근거 인용을 보여 줍니다.</p>
        {gradable && (
          <p className="text-sm">
            <Link href={`/interview/present?cardId=${cardId}`} className="text-indigo-700 underline underline-offset-2" data-testid="ai-present-link">
              이 카드로 발표 연습
            </Link>
          </p>
        )}
      </header>
      {!gradable ? (
        <Notice testId="ai-not-gradable" title="이 카드는 AI 면접관을 쓸 수 없습니다">
          10점 채점 기준이 있는 서술형 카드만 지원합니다.{" "}
          <Link href={`/questions/${cardId}`} className="underline underline-offset-2">
            카드 화면에서 풀기
          </Link>
        </Notice>
      ) : !base ? (
        <Notice testId="ai-file-mode-notice" title="API 서버가 필요합니다">
          AI 면접 기록은 Rust API(SQLite)에 저장됩니다. <code>STUDY_API_URL</code> 과 <code>STUDY_API_TOKEN</code> 을 설정하면 쓸 수 있습니다.
        </Notice>
      ) : !status?.available ? (
        <Notice testId="ai-unavailable" title="로컬 모델을 쓸 수 없습니다">
          Ollama 가 꺼져 있거나 모델이 없거나, AI 라우트가 꺼져 있습니다 (<code>STUDY_API_TOKEN</code> 필요, docs/SELF_HOSTING.md &quot;로컬 AI&quot;).{" "}
          <Link href={`/questions/${cardId}`} className="underline underline-offset-2" data-testid="ai-self-grade-link">
            자가평가로 진행
          </Link>
        </Notice>
      ) : (
        <AiInterviewer cardId={cardId} promptMd={card.promptMd} mockSessionId={mock} model={status.model} problems={status.judge ? problems : []} />
      )}
    </div>
  );
}

function Notice({ testId, title, children }: { testId: string; title: string; children: React.ReactNode }) {
  return (
    <Card data-testid={testId}>
      <CardHeader>
        <CardTitle className="text-base">{title}</CardTitle>
      </CardHeader>
      <CardContent className="text-sm text-slate-700">{children}</CardContent>
    </Card>
  );
}
