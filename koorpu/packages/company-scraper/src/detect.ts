// Origin: clean-room 2026-10-07, own URL-pattern table. Author: OpenCode agent.

export interface DetectedBoard {
  board: "amazon" | "greenhouse" | "lever" | "smartrecruiters" | "workday" | "ashby" | "darwinbox" | "keka" | "unknown";
  slug?: string;
  hint: string;
}

function hostMatches(host: string, domain: string): boolean {
  return host === domain || host.endsWith(`.${domain}`);
}

/** Identify which supported board owns a careers URL (used by `discover` + detail routing). */
export function detectBoard(url: string): DetectedBoard {
  let u: URL;
  try {
    u = new URL(url);
  } catch {
    return { board: "unknown", hint: "not a URL" };
  }
  if (u.protocol !== "http:" && u.protocol !== "https:") {
    return { board: "unknown", hint: "unsupported URL scheme" };
  }
  const host = u.hostname.toLowerCase();
  const path = u.pathname;
  if (hostMatches(host, "amazon.jobs")) return { board: "amazon", hint: "amazon.jobs search/detail API" };
  if (hostMatches(host, "greenhouse.io")) {
    const slug = path.split("/").filter(Boolean)[0];
    return { board: "greenhouse", slug, hint: `boards-api.greenhouse.io/v1/boards/${slug ?? "<slug>"}/jobs` };
  }
  if (hostMatches(host, "lever.co")) {
    const slug = path.split("/").filter(Boolean)[0];
    return { board: "lever", slug, hint: `api.lever.co/v0/postings/${slug ?? "<slug>"}?mode=json` };
  }
  if (hostMatches(host, "smartrecruiters.com")) {
    return { board: "smartrecruiters", hint: "api.smartrecruiters.com/v1/companies/<id>/postings" };
  }
  if (hostMatches(host, "myworkdayjobs.com")) {
    // Slug packs tenant/site/instance (legacy "tenant/site[/n]" convention):
    // host <tenant>.wd<N> + first path segment after optional en-US locale.
    const tenant = host.split(".")[0];
    const instance = host.match(/\.wd(\d+)\./)?.[1] ?? "3";
    const segments = path.split("/").filter(Boolean);
    const site = (segments[0]?.toLowerCase() === "en-us" ? segments[1] : segments[0]) ?? "";
    return {
      board: "workday",
      slug: `${tenant}/${site}/${instance}`,
      hint: "<tenant>.wdN.myworkdayjobs.com/wday/cxs/<tenant>/<site>/jobs",
    };
  }
  if (hostMatches(host, "ashbyhq.com")) {
    const slug = path.split("/").filter(Boolean)[0];
    return { board: "ashby", slug, hint: `api.ashbyhq.com/non-authed/posting-api/job-board/${slug ?? "<slug>"}` };
  }
  if (hostMatches(host, "darwinbox.in") || hostMatches(host, "darwinbox.com")) {
    const tenant = host.split(".")[0];
    return { board: "darwinbox", slug: tenant, hint: `${tenant}.${host.endsWith(".com") ? "darwinbox.com" : "darwinbox.in"}/ms/candidateapi/careers/jobs` };
  }
  if (hostMatches(host, "keka.com")) {
    const tenant = host.split(".")[0];
    return { board: "keka", slug: tenant, hint: `${tenant}.keka.com/careers/api/jobs` };
  }
  return { board: "unknown", hint: "no supported board pattern matched" };
}

