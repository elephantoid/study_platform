/**
 * DNS rebinding 방어 (docs/AI_INTERVIEWER.md §4 T2). 악성 사이트가 자기 도메인을 127.0.0.1 로 다시 풀면
 * 브라우저는 그 요청을 "같은 출처" 로 보내고 Server Action 의 Origin 검사(Origin = Host)도 통과한다.
 * 그 요청의 Host 는 공격자 도메인이므로, Host 를 이 기기 이름으로 제한하면 막힌다.
 *
 * 허용: localhost, *.localhost (RFC 6761: 브라우저가 루프백으로만 푼다 — k8s local-ingress 의 study.localhost),
 * 127.0.0.0/8, [::1], 그리고 STUDY_ALLOWED_HOSTS (쉼표 구분, 예: Tailscale 이름 mac.tailnet.ts.net).
 * 포트는 보지 않는다. 대소문자 무시.
 *
 * `*.localhost` 를 통째로 허용하는 이유: rebinding 은 공격자가 그 이름의 DNS 답을 정할 수 있어야 한다.
 * `.localhost` 는 루트에 위임이 없는 예약 TLD 라 공개 DNS 로는 답을 줄 수 없다 (로컬 리졸버를 장악한 공격자는
 * 이미 이 방어 밖이다). Chrome·Firefox 는 이름 해석 없이 루프백으로 보낸다.
 */

const IPV4_LOOPBACK = /^127(\.(25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)){3}$/;

/** "host:port" / "[v6]:port" → 소문자 호스트 이름. 형식이 틀리면 null. */
export function hostName(header: string | null | undefined): string | null {
  const h = header?.trim().toLowerCase();
  if (!h) return null;
  if (h.startsWith("[")) {
    const end = h.indexOf("]");
    if (end < 0) return null;
    const rest = h.slice(end + 1);
    if (rest && !/^:\d{1,5}$/.test(rest)) return null;
    return h.slice(0, end + 1);
  }
  const m = /^([a-z0-9.-]+)(:\d{1,5})?$/.exec(h);
  return m ? m[1].replace(/\.$/, "") : null;
}

export function parseAllowedHosts(raw: string | undefined): string[] {
  return (raw ?? "")
    .split(",")
    .map((s) => hostName(s))
    .filter((s): s is string => s !== null);
}

export function isAllowedHost(header: string | null | undefined, extra: readonly string[] = []): boolean {
  const name = hostName(header);
  if (!name) return false;
  if (name === "localhost" || name.endsWith(".localhost")) return true;
  if (name === "[::1]" || IPV4_LOOPBACK.test(name)) return true;
  return extra.includes(name);
}
