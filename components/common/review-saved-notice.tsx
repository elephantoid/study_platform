import Link from "next/link";

/**
 * API 모드(STUDY_API_URL 있음) 전용 안내. 복습은 로그인 없이 /review 에서 서버에 바로 저장된다 (단일 사용자, API.md §4).
 * 그래서 이 모드에서는 "비로그인(열람 전용)" 배너(AuthGateBanner) 대신 이것을 보여 준다. 파일 모드는 저장소가 없어 배너를 유지한다.
 */
export function ReviewSavedNotice() {
  return (
    <p data-testid="review-live-notice" className="rounded-xl border border-emerald-200 bg-emerald-50 p-3 text-xs text-emerald-950 sm:text-sm">
      FSRS 복습 기록은{" "}
      <Link href="/review" className="font-semibold text-emerald-900 underline underline-offset-2">
        복습 큐
      </Link>
      에서 평가하면 바로 저장됩니다 (로그인 불필요).
    </p>
  );
}
