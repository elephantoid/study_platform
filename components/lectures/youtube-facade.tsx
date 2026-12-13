import { formatTimestamp } from "@/lib/format";

/**
 * YouTube 임베드를 누르기 전까지 띄우지 않는 자리표시자.
 * 교차 출처 iframe 이 있으면 모바일에서 스크롤 매 프레임 문서 전체를 다시 그리고(390px 측정 411회 → 3회),
 * YouTube 스크립트도 첫 로드에 받는다. 재생 버튼이나 근거 시각을 누를 때 부모가 iframe 으로 바꾼다.
 * 소유자가 외부 임베드를 막은 영상도 있어 원본 링크를 함께 둔다.
 */
export function YouTubeFacade({
  videoId,
  title,
  startSec,
  onPlay,
}: {
  videoId: string;
  title: string;
  startSec: number;
  onPlay: () => void;
}) {
  const at = formatTimestamp(startSec);
  return (
    <>
      <button
        type="button"
        onClick={onPlay}
        aria-label={`강의 영상 재생 (${at}부터)`}
        data-testid="youtube-facade"
        className="group absolute inset-0 flex cursor-pointer items-center justify-center focus-visible:outline focus-visible:outline-2 focus-visible:-outline-offset-4 focus-visible:outline-white"
      >
        {/* 장식 이미지다. 이름은 버튼의 aria-label 이 맡는다. next/image 최적화를 거치지 않고 ytimg 에서 바로 받는다. */}
        {/* eslint-disable-next-line @next/next/no-img-element */}
        <img
          src={`https://i.ytimg.com/vi/${videoId}/hqdefault.jpg`}
          alt=""
          decoding="async"
          className="absolute inset-0 h-full w-full object-cover opacity-80 transition-opacity group-hover:opacity-100"
        />
        <span className="relative flex items-center gap-2 rounded-full bg-slate-950/80 py-2 pl-3 pr-4 text-sm font-semibold text-white shadow-sm">
          <svg aria-hidden="true" viewBox="0 0 24 24" className="h-5 w-5 fill-current">
            <path d="M8 5.14v13.72a1 1 0 0 0 1.5.86l11-6.86a1 1 0 0 0 0-1.72l-11-6.86A1 1 0 0 0 8 5.14Z" />
          </svg>
          <span className="tabular-nums">{at}부터 재생</span>
        </span>
      </button>
      <a
        href={`https://www.youtube.com/watch?v=${videoId}&t=${Math.floor(startSec)}s`}
        target="_blank"
        rel="noopener noreferrer"
        aria-label={`${title} — YouTube에서 ${at}부터 보기 (새 창)`}
        className="absolute bottom-2 right-2 rounded-md bg-slate-950/80 px-2 py-1 text-xs font-medium text-white hover:bg-slate-950 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-white"
      >
        YouTube에서 보기 ↗
      </a>
    </>
  );
}
