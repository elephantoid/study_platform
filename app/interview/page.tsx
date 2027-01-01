import Link from "next/link";
import { connection } from "next/server";
import { MockInterview } from "@/components/interview/mock-interview";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { getReadiness, mockApiUrl } from "@/lib/interview/api";

export const metadata = { title: "모의면접 — AI Tech Study Platform" };

/**
 * 빅테크 기술면접 모의면접과 준비도 (docs/API.md §6). 세션·점수는 서버 SQLite 에 남으므로 API 모드에서만 연다.
 * 실패는 숨기지 않는다 (복습 화면과 같은 정책).
 */
export default async function InterviewPage() {
  await connection();
  const base = mockApiUrl();
  return (
    <div className="mx-auto max-w-4xl space-y-4">
      <header className="space-y-1">
        <h1 className="text-xl font-bold text-slate-900">모의면접</h1>
        <p className="text-sm text-slate-600">영역을 고르면 약한 카드부터 출제합니다. 시간이 끝나면 답이 공개되고, 1–4점으로 스스로 채점합니다.</p>
        <p className="text-sm">
          <Link href="/interview/present" className="text-indigo-700 underline underline-offset-2" data-testid="present-link">
            발표 연습 (3·5·10분, 녹음 또는 글)
          </Link>
        </p>
      </header>
      {base ? <MockInterview initialReadiness={await getReadiness(base)} /> : <FileModeNotice />}
    </div>
  );
}

function FileModeNotice() {
  return (
    <Card data-testid="mock-file-mode-notice">
      <CardHeader>
        <CardTitle className="text-base">API 서버가 필요합니다</CardTitle>
      </CardHeader>
      <CardContent className="text-sm text-slate-700">
        모의면접 기록과 준비도는 Rust API(SQLite)에 저장됩니다. <code>STUDY_API_URL</code> 을 설정하면 이 화면을 쓸 수 있습니다.
      </CardContent>
    </Card>
  );
}
