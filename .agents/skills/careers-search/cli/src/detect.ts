// URL detection: from a careers URL, identify the board kind, the tenant slug
// and (when present) the posting id. Used by `detail` and by /apply handoff.

export interface DetectedBoard {
  board: string
  slug: string | null
  id: string | null
  /** Seeded company board when the URL matches a registry row. */
  company?: import("./types.js").CompanyBoard
}

export function detectBoards(url: string): DetectedBoard[] {
  let u: URL
  try {
    u = new URL(url)
  } catch {
    return []
  }
  if (u.protocol !== "http:" && u.protocol !== "https:") return []

  const host = u.hostname.toLowerCase()
  const path = u.pathname
  const out: DetectedBoard[] = []
  let hm: RegExpMatchArray | null
  let pm: RegExpMatchArray | null

  if ((host === "amazon.jobs" || host.endsWith(".amazon.jobs")) && (pm = path.match(/^\/(?:en\/)?jobs?\/([a-z0-9]+)/i))) {
    out.push({ board: "amazon", slug: "amazon", id: pm[1] })
  } else if (host === "careers.google.com" && /^\/jobs\/results\//i.test(path)) {
    out.push({ board: "google-careers (no connector — see docs/COMPANY_PORTAL_SCRAPER.md)", slug: null, id: null })
  } else if (host === "jobs.careers.microsoft.com") {
    out.push({ board: "microsoft-careers (no connector — see docs/COMPANY_PORTAL_SCRAPER.md)", slug: null, id: null })
  } else if (host === "careers.salesforce.com" && (pm = path.match(/^\/en\/jobs\/([^/?#]+)/i))) {
    out.push({ board: "salesforce", slug: "salesforce", id: pm[1].replace(/\/$/, "") })
  // Greenhouse serves regional boards (job-boards.eu.greenhouse.io, etc.) —
  // allow an optional region segment between the host and the slug.
  } else if (/^(?:job-boards(?:\.[a-z]{2})?|boards)\.greenhouse\.io$/i.test(host) && (pm = path.match(/^\/([a-z0-9_-]+)(?:\/jobs\/([a-z0-9]+))?/i))) {
    out.push({ board: "greenhouse", slug: pm[1], id: pm[2] ?? null })
  } else if (/^jobs\.(?:eu\.)?lever\.co$/i.test(host) && (pm = path.match(/^\/([a-z0-9_-]+)(?:\/([a-z0-9-]+))?/i))) {
    out.push({ board: "lever", slug: pm[1], id: pm[2] ?? null })
  } else if (host === "jobs.ashbyhq.com" && (pm = path.match(/^\/([a-z0-9_-]+)(?:\/([a-z0-9-]+))?/i))) {
    out.push({ board: "ashby", slug: pm[1], id: pm[2] ?? null })
  } else if (host === "jobs.smartrecruiters.com" && (pm = path.match(/^\/([A-Za-z0-9_-]+)(?:\/([A-Za-z0-9-]+))?/i))) {
    out.push({ board: "smartrecruiters", slug: pm[1], id: pm[2] ?? null })
  } else if ((hm = host.match(/^([a-z0-9-]+)\.eightfold\.ai$/i)) && (pm = path.match(/^\/careers(?:\/job)?\/([A-Za-z0-9._-]+)/i))) {
    out.push({ board: "eightfold", slug: hm[1], id: pm[1] ?? null })
  } else if ((hm = host.match(/^([a-z0-9]+)\.wd\d+\.myworkdayjobs\.com$/i)) && (pm = path.match(/^\/(?:en-US\/)?([a-zA-Z0-9]+)(?:\/job\/([A-Za-z0-9._-]+))?/i))) {
    out.push({ board: "workday", slug: `${hm[1]}/${pm[1]}`, id: pm[2] ?? null })
  }
  return out
}
