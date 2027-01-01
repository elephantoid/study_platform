// 외부 유료 AI 호출 0 보장, 의존성·코드 층 (docs/AI_INTERVIEWER.md §4.1).
// 비용 $0 결정: 모델은 이 Mac 의 Ollama·whisper-server 만 쓴다. 제공자 SDK·호스트·키가 들어오면 CI 가 빨개진다.
import { test } from "node:test";
import assert from "node:assert/strict";
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative } from "node:path";

const ROOT = join(import.meta.dirname, "..", "..");

const PAID_PACKAGES = {
  npm: ["ai", "openai", "@anthropic-ai/sdk", "@google/genai", "@google/generative-ai", "@ai-sdk/"],
  cargo: ["anthropic", "async-openai", "openai", "genai", "google-generative-ai"],
  python: ["anthropic", "openai", "google-genai", "google-generativeai", "litellm"],
};
const PAID_HOSTS = [
  "api.anthropic.com",
  "api.openai.com",
  "generativelanguage.googleapis.com",
  "aiplatform.googleapis.com",
  "ai-gateway.vercel.sh",
  "ollama.com",
];
const PAID_KEYS = ["ANTHROPIC_API_KEY", "OPENAI_API_KEY", "GEMINI_API_KEY", "GOOGLE_API_KEY", "AI_GATEWAY_API_KEY"];
/** 브라우저가 모델 서버 주소를 알 이유가 없다. web 코드·번들에 있으면 안 된다. */
const MODEL_SERVER_MARKERS = ["11434", "8178", "host.docker.internal", "STUDY_LLM_URL", "STUDY_STT"];

function files(dir: string, exts: string[]): string[] {
  if (!existsSync(dir)) return [];
  const out: string[] = [];
  for (const name of readdirSync(dir)) {
    const p = join(dir, name);
    if (statSync(p).isDirectory()) out.push(...files(p, exts));
    else if (exts.some((e) => p.endsWith(e))) out.push(p);
  }
  return out;
}

/** 대소문자 무시 (`API.OPENAI.COM` 도 같은 호스트다). */
const hits = (paths: string[], needles: string[]) =>
  paths.flatMap((p) => {
    const text = readFileSync(p, "utf8").toLowerCase();
    return needles.filter((n) => text.includes(n.toLowerCase())).map((n) => `${relative(ROOT, p)}: ${n}`);
  });

const isPaidNpm = (name: string) =>
  PAID_PACKAGES.npm.some((p) => (p.endsWith("/") ? name.startsWith(p) : name === p));

test("잠금 파일에 유료 AI SDK 가 없다", () => {
  const lock = JSON.parse(readFileSync(join(ROOT, "package-lock.json"), "utf8")) as {
    packages: Record<string, { name?: string; resolved?: string }>;
  };
  // 설치 경로 이름과, 별칭(`"x": "npm:openai@…"`)이면 남는 실제 이름·tarball 주소를 모두 본다.
  const npm = Object.entries(lock.packages).flatMap(([path, entry]) => {
    const names = [path.split("node_modules/").pop() ?? "", entry.name ?? ""];
    const tarball = entry.resolved?.match(/registry\.npmjs\.org\/(@[^/]+\/[^/]+|[^/@]+)\/-\//)?.[1] ?? "";
    return [...names, tarball].filter((n) => n && isPaidNpm(n)).map((n) => `${path}: ${n}`);
  });
  assert.deepEqual(npm, [], "package-lock.json");
  const pkg = readFileSync(join(ROOT, "package.json"), "utf8");
  assert.doesNotMatch(pkg, /"npm:(openai|ai|@anthropic-ai\/sdk|@google\/genai|@ai-sdk\/[^@"]+)@/, "package.json 별칭");

  const names = (file: string) =>
    [...readFileSync(join(ROOT, file), "utf8").matchAll(/^name = "([^"]+)"$/gm)].map((m) => m[1]);
  assert.deepEqual(names("server/Cargo.lock").filter((n) => PAID_PACKAGES.cargo.includes(n)), [], "server/Cargo.lock");
  assert.deepEqual(names("pipeline/uv.lock").filter((n) => PAID_PACKAGES.python.includes(n)), [], "pipeline/uv.lock");
});

test("앱 코드에 유료 AI 호스트·키가 없다", () => {
  const code = [
    ...files(join(ROOT, "server", "src"), [".rs"]),
    ...["app", "lib", "components"].flatMap((d) => files(join(ROOT, d), [".ts", ".tsx", ".js", ".mjs"])),
    ...["proxy.ts", "next.config.ts"].map((f) => join(ROOT, f)).filter(existsSync),
  ];
  assert.ok(code.length > 50, `scanned only ${code.length} files`);
  assert.deepEqual(hits(code, [...PAID_HOSTS, ...PAID_KEYS]), []);
});

test("web 코드는 모델 서버를 모른다 (server 만 부른다)", () => {
  const web = ["app", "lib", "components"].flatMap((d) => files(join(ROOT, d), [".ts", ".tsx", ".js", ".mjs"]));
  assert.deepEqual(hits(web, MODEL_SERVER_MARKERS), []);
});

// CI 는 빌드 뒤 REQUIRE_BUNDLE=1 로 이 파일을 한 번 더 돌린다 (.github/workflows/web.yml).
test("브라우저 번들에 모델 서버 주소·유료 호스트가 없다", (t) => {
  const dir = join(ROOT, ".next", "static");
  if (!existsSync(dir)) {
    assert.notEqual(process.env.REQUIRE_BUNDLE, "1", ".next/static 이 없다 (빌드 뒤에 돌려야 한다)");
    t.skip("빌드 전");
    return;
  }
  const bundle = files(dir, [".js"]);
  assert.ok(bundle.length > 0);
  assert.deepEqual(hits(bundle, [...MODEL_SERVER_MARKERS, ...PAID_HOSTS, ...PAID_KEYS]), []);
});
