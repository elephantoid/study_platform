import { test } from "node:test";
import assert from "node:assert/strict";
import { hostName, isAllowedHost, parseAllowedHosts } from "../../lib/security/allowed-host";

test("이 기기 이름만 허용한다 (DNS rebinding)", () => {
  for (const h of ["localhost", "localhost:3000", "LOCALHOST:3000", "study.localhost", "127.0.0.1:3100", "127.1.2.3", "[::1]:3000", "localhost."]) {
    assert.equal(isAllowedHost(h), true, h);
  }
  for (const h of [
    "evil.example",
    "evil.example:3000",
    "localhost.evil.example",
    "127.0.0.1.evil.example",
    "128.0.0.1",
    "127.0.0.256",
    "0.0.0.0",
    "192.168.0.10:3000",
    "[::2]",
    "",
    null,
    undefined,
    "localhost:abc",
    "[::1]x",
    "a b",
  ]) {
    assert.equal(isAllowedHost(h), false, String(h));
  }
});

test("STUDY_ALLOWED_HOSTS 로 이름을 더한다", () => {
  const extra = parseAllowedHosts(" mac.tailnet.ts.net , bad host ,Study.Lan:8443");
  assert.deepEqual(extra, ["mac.tailnet.ts.net", "study.lan"]);
  assert.equal(isAllowedHost("mac.tailnet.ts.net:3000", extra), true);
  assert.equal(isAllowedHost("study.lan", extra), true);
  assert.equal(isAllowedHost("other.ts.net", extra), false);
  assert.equal(hostName("[::1]:3000"), "[::1]");
});
