// Origin: Phase 1.4 (2026-12-10), outcome-pattern reporting.
//
// Pure counting over tracker rows (+ seen explanations joined by exact URL).
// No model calls, no inferred joins: a gate verdict is only counted for a
// tracked application whose `source` URL matches a seen entry byte-for-byte.
// Every rate ships with its n and a small-n caveat — descriptive, never causal.

import { TRACKER_STATUSES } from "./contract.js";
import { normalizeStatus } from "./tracker.js";

export const ADVANCED_STATUSES = ["interview", "offer", "hired"] as const;
export const SMALL_N_THRESHOLD = 8;

export interface PatternGroup {
  group: string;
  n: number;
  advanced: number;
  /** advanced/n rounded to 4dp; null when n is 0. */
  rate: number | null;
  small_n: boolean;
}

export interface GatePattern {
  gate: string;
  pass: { n: number; advanced: number };
  fail: { n: number; advanced: number };
  flag: { n: number; advanced: number };
  other: number;
}

export interface SeenGateEntry {
  url: string;
  gates: { gate: string; verdict: string }[];
}

export interface PatternReport {
  version: 1;
  rows: number;
  submitted: number;
  advanced: number;
  funnel: Record<string, number>;
  byChannel: PatternGroup[];
  byPortal: PatternGroup[];
  bySector: PatternGroup[];
  byFitBand: PatternGroup[];
  byGate: GatePattern[] | null;
  gateJoin: { joined: number; trackedWithSource: number } | null;
  caveats: string[];
}

function rate(advanced: number, n: number): number | null {
  return n === 0 ? null : Math.round((advanced / n) * 10000) / 10000;
}

function groupRows(rows: { group: string; advanced: boolean }[]): PatternGroup[] {
  const by = new Map<string, PatternGroup>();
  for (const r of rows) {
    const g = by.get(r.group) ?? { group: r.group, n: 0, advanced: 0, rate: null, small_n: true };
    g.n += 1;
    if (r.advanced) g.advanced += 1;
    by.set(r.group, g);
  }
  const out = [...by.values()];
  for (const g of out) {
    g.rate = rate(g.advanced, g.n);
    g.small_n = g.n < SMALL_N_THRESHOLD;
  }
  out.sort((a, b) => b.n - a.n || a.group.localeCompare(b.group));
  return out;
}

export function portalHost(source: string): string {
  const s = source.trim();
  if (!s) return "unknown";
  try {
    return new URL(s).hostname.toLowerCase().replace(/^www\./, "");
  } catch {
    return "unknown";
  }
}

export function fitBand(fitRating: string): string {
  const v = Number(fitRating);
  if (!fitRating.trim() || !Number.isFinite(v)) return "unknown";
  if (v >= 70) return "70+";
  if (v >= 40) return "40-69";
  return "<40";
}

export function buildPatternReport(
  trackerRows: readonly Record<string, string>[],
  seen?: readonly SeenGateEntry[],
): PatternReport {
  const funnel: Record<string, number> = Object.fromEntries(TRACKER_STATUSES.map((s) => [s, 0]));
  const submitted: Record<string, string>[] = [];
  let advancedTotal = 0;
  for (const row of trackerRows) {
    const status = normalizeStatus(row.status ?? "");
    if (status in funnel) funnel[status] += 1;
    else funnel[status] = (funnel[status] ?? 0) + 1;
    if (status === "drafted" || status === "") continue;
    submitted.push(row);
    if ((ADVANCED_STATUSES as readonly string[]).includes(status)) advancedTotal += 1;
  }
  const isAdvanced = (row: Record<string, string>) =>
    (ADVANCED_STATUSES as readonly string[]).includes(normalizeStatus(row.status ?? ""));
  const clean = (v: string | undefined) => (v?.trim() ? v.trim() : "unknown");

  let byGate: GatePattern[] | null = null;
  let gateJoin: PatternReport["gateJoin"] = null;
  if (seen) {
    const byUrl = new Map<string, SeenGateEntry>();
    for (const s of seen) if (s.url && !byUrl.has(s.url)) byUrl.set(s.url, s);
    const gates = new Map<string, GatePattern>();
    let joined = 0;
    let trackedWithSource = 0;
    for (const row of submitted) {
      const url = (row.source ?? "").trim();
      if (!url) continue;
      trackedWithSource += 1;
      const entry = byUrl.get(url);
      if (!entry) continue;
      joined += 1;
      const adv = isAdvanced(row);
      for (const g of entry.gates ?? []) {
        const rec = gates.get(g.gate) ?? { gate: g.gate, pass: { n: 0, advanced: 0 }, fail: { n: 0, advanced: 0 }, flag: { n: 0, advanced: 0 }, other: 0 };
        const bucket = g.verdict === "PASS" ? rec.pass : g.verdict === "FAIL" ? rec.fail : g.verdict === "FLAG" ? rec.flag : null;
        if (bucket) {
          bucket.n += 1;
          if (adv) bucket.advanced += 1;
        } else rec.other += 1;
        gates.set(g.gate, rec);
      }
    }
    byGate = [...gates.values()].sort((a, b) => a.gate.localeCompare(b.gate));
    gateJoin = { joined, trackedWithSource };
  }

  return {
    version: 1,
    rows: trackerRows.length,
    submitted: submitted.length,
    advanced: advancedTotal,
    funnel,
    byChannel: groupRows(submitted.map((r) => ({ group: clean(r.channel), advanced: isAdvanced(r) }))),
    byPortal: groupRows(submitted.map((r) => ({ group: portalHost(r.source ?? ""), advanced: isAdvanced(r) }))),
    bySector: groupRows(submitted.map((r) => ({ group: clean(r.sector), advanced: isAdvanced(r) }))),
    byFitBand: groupRows(submitted.map((r) => ({ group: fitBand(r.fit_rating ?? ""), advanced: isAdvanced(r) }))),
    byGate,
    gateJoin,
    caveats: [
      `Denominator is submitted applications (status not drafted/empty, n=${submitted.length}); advanced = interview|offer|hired (n=${advancedTotal}).`,
      `Groups with n < ${SMALL_N_THRESHOLD} are flagged small_n — rates there are unstable; read counts, not rates.`,
      "Rates are descriptive over your own tracker, not causal effects and not benchmarks against other candidates.",
      ...(byGate ? [`Gate verdicts joined by exact source-URL match to seen_jobs.json (${gateJoin?.joined}/${gateJoin?.trackedWithSource} tracked rows joined).`] : ["No seen_jobs.json supplied: per-gate section omitted rather than guessed."]),
    ],
  };
}
