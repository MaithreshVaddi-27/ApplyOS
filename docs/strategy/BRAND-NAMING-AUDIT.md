# Brand Naming Audit & Preliminary Conflict Screening

> **Status:** **Selected working brand direction: `Candimark`** *(user-chosen on `2026-12-20`, pending final live registry, domain, and official trademark clearance — GitHub repo name, remote URL, Cargo crate names, and public branding are NOT renamed yet).*  
> **Scope:** Independent product identity to replace the transitional `ApplyOS` name.  
> **Legal Disclaimer:** Preliminary public web searches **cannot** establish that any candidate name is legally unique, registrable, or free of trademark infringement. Direct checks across **IP India**, **WIPO Global Brand Database**, **USPTO TSDR/Trademark Search** (Nice Classes **9**, **35**, and **42** — plus **Class 5** phonetic check for `Candid`/`Kandid`), live package registries, GitHub handles, and domain registrars — followed by qualified trademark counsel review — are required before adopting a permanent name.

---

## 0. Selected Direction (`2026-12-20`): `Candimark`

Following review of Round 1 (`Faircourse` / `Helmway` were judged too generic/nautical to signal the actual use case and users), a focused **Round 2** screened ~30 use-case-native, candidate-first candidates (`Candi-`, `Role-`, `Vok-`, `Vita-`, `Doss-`, `Cred-`, `Pruv-`, `Apt-`, `Offe-`).

### Why `Candimark` Won
- **Reflects the users:** Explicitly **candidate-first** (students, freshers, career switchers, experienced & non-SWE professionals) — not HR/recruiter tooling.
- **Reflects the use case:** **Candi** (*candidate* + *candid* truth) + **mark** (evidence-backed scoring, verified claims, ATS-checked CVs, zero fake hype).
- **Clean tech/career slate:** Zero software, AI, career, HR, or GitHub collisions surfaced in public web search.
- **Strong ergonomics:** `candimark discover | evaluate | prepare | track`; say-once, spell-once globally (`CAN-di-mark`).
- **Tagline:** *Candidate-first career intelligence. Local, verified, yours.*
- **Phonetic watchout (to clear legally):** `Candi-` slightly recalls *Candid* (clear aligners in US; Glenmark's Class 5 pharma mark *Kandid/Candid* in India) and English *candy*. Low direct overlap with Nice Classes 9/35/42, but explicitly check during trademark clearance.

### Round 2 Surviving Alternatives (Clean in Software/AI/Career/GitHub)
| Candidate | Meaning / Angle | Observed Hits |
|---|---|---|
| **`Candigraph`** | Graph connecting *profile → roles → gaps → growth → outcomes* | None found |
| **`Candidock`** | One local-first *dock* / workspace for the full career lifecycle | None found |
| **`Meritbook`** | Verified merit record (non-`Candi-` fallback) | Unrelated mindfulness repo & university page only |

### Round 2 Eliminated Collisions (Verified via `search_web`, `2026-12-20`)
| Candidate | Concrete Conflict(s) Found |
|---|---|
| `Kandit` | `kandit.fr` (French student job-search & *alternance* tracker!) + `kanditnews.com` |
| `Rolemarks` / `Rolemark` | `rolemarks.com` (resume-to-visual-profile career platform!) |
| `RoleVault` | `rolevault.app` (job tracker + tailored resumes + Chrome extension!) |
| `RoleDesk` | `roledesk.app` / `getroledesk.com` (local macOS job-search app!) |
| `RoleLens` | `rolelens.in` (Bengaluru hiring intelligence!) + Chrome ext + OSS resume analyzer |
| `Roleward` | GitHub AI job-hunting workbench & agent skill! |
| `Rolefold` | `rolefold.pro` (AI role-file desk) |
| `RoleStack` | `rolestack.ai` (AI job application platform for Greenhouse/Lever/Workday/Ashby!) |
| `RoleProof` | Evidence-based job-matching & resume tool (`hmdali.com`) |
| `RoleLedger` | `roleledger.foundertwo.com` (account-free job application tracker!) |
| `Rolebrief` | Interview guides + *JobApply Desk* |
| `RoleBench` | `rolellm/RoleBench` (major LLM benchmark on GitHub) |
| `Rolebook` | `rolebook.dev` (Apache-2.0 CLI/SDK) |
| `Candidex` | Job tracker Chrome extension + `candidex.app` recruiting platform |
| `Candikit` | *Candikit-N* topical antifungal cream (India pharma — severe brand mismatch!) |
| `Dossier` / `Dossiq` | `AienTech/dossier` (OSS self-hosted AI job/resume app!) + `dossiq` document AI |
| `Aptora` | `aptora.io` (AI career profile + MCP matching platform!) + `aptora.com` ERP |
| `Offera` | `offera.pro` (AI career intelligence workspace!) |
| `OfferProof` | `offerproof.net` + job/internship verification Devpost projects |
| `Vokara` | `getvokara.com` (AI interview/communication coach!) |
| `Vokar` / `Voket` / `Vokel` / `Vokla` / `Vokun` | `vokar` macOS voice app, `voket.in` AI learning, `vokel` AI app, `vokla` dictation, `vokun` Arch tool |
| `Vocat` | `modelpath-dev/Vocat` (OSS real-time AI interview agent!) |
| `Curri` / `Curriculo` | `curri-ai.com` (AI resume tailor!), `curriculo.me` |
| `Vritt` / `Vritti` | `vrittos.ai`, `vritti-ai-platforms` (GitHub) |
| `Pruva` / `Pruvn` | `pruva.ai` (Product OS), `pruvabusiness.com`, `pruvn.io` / `pruvn.in` |
| `Vitana` / `VitaDeck` / `Vitaledger` | `vitanaprivatelimited.com`, PS Vita `vitadeck`, `vitaledger` |
| `Vitam` / `APTET` / `Mertis` / `Caryon` | French govt archive `ProgrammeVitam`, Andhra Pradesh exam, `mertis.io`, `KaryonTech` Rust crates |
| `Ouvra` / `Provet` / `Credet` / `Kandera` | `ouvra.ca`, `Provet Cloud`, `Credet` fintech, Indian historical community name |

---

## 1. Round 1 Archive — Naming Brief & Design Criteria

We intentionally excluded generic compounds (`CareerAI`, `JobPilot`, `ApplyHub`, `CareerOS`, `ResumeAI`, `JobCopilot`) and coined tech suffixes (`-ai`, `-os`, `-ly`, `-ix`).

Target qualities:
1. **Distinctive & ownable:** Low collision density in software, AI, recruiting, HR, and open-source ecosystems.
2. **Globally welcoming & non-SWE:** Appeals equally to students, freshers, career switchers, designers, analysts, clinicians, marketers, and engineers.
3. **Metaphor alignment:** Clarity, fair judgment, honest grounding, deliberate trajectory, and personal agency (not spam/hustle/automation).
4. **Say-once, spell-once:** Clear English pronunciation and straightforward spelling internationally.
5. **Clean technical ergonomics:** Works well as a CLI binary name, GitHub org, Rust crate prefix, domain, and UI wordmark.

---

## 2. Key Empirical Market Finding

Across **45+ screened candidates** (30+ search queries executed on `2026-12-20`), **single-word maritime, surveying, carpentry, and publishing metaphors are heavily saturated** by 2025–2026 AI coding-agent tools, MCP servers, and HR/recruiting startups.

Examples that looked strong on paper but failed conflict screening:
- **Proofmark** → *verified professional profiles for recruiters in India* (`proofmark.in`).
- **Colophon** → `colophon-group/jobseek` (open-source job-search tracker with MCP).
- **Muster** → Indian AI HRMS/ATS/payroll platform (`musterone.tech`).
- **Fairhelm** → *Fairhelm Systems*, software company in Bangalore (`fairhelmsystems.com`).
- **Talvyn** → phonetic match to *Talvin AI*, AI recruiting voice screening (`talvin.ai`).
- **Rhumb / Rhumbline** → executive search/talent mapping + AI agent gateways (`rhumbprotocol.dev`, `rhumbline.ai`).

**Strategic conclusion:** **Distinctive, meaningful two-root English compounds** dramatically outperform single-word metaphors on availability, clarity, and legal risk reduction.

---

## 3. Ranked Top 10 Shortlist

**Scoring Rubric (1–5 per dimension, max 30):**
- **Dist.** — Distinctiveness (avoids category clichés)
- **Mem.** — Memorability & metaphor resonance
- **D/GH\*** — Observed domain & GitHub viability *(capped ≤4 until live registrar & exact handle checks run)*
- **TM\*** — Observed trademark/category safety *(5 = lowest risk; capped ≤4 until official IP India/WIPO/USPTO portal search)*
- **Glob.** — Global & non-SWE appeal
- **Pron.** — Pronunciation & spelling simplicity

| Rank | Candidate | Core Meaning | Dist. | Mem. | D/GH\* | TM\* | Glob. | Pron. | Total | Preliminary Status |
|---:|---|---|---:|---:|---:|---:|---:|---:|---:|---|
| 1 | **Faircourse** | Fair judgment + deliberate trajectory | 4 | 5 | 3 | 4 | 5 | 5 | **26** | **Strong Lead** |
| 2 | **Helmway** | Steering + path forward | 4 | 4 | 4 | 4 | 4 | 4 | **24** | **Strong Lead** |
| 3 | **Helmwright** | Maker/craftsman of your heading | 5 | 4 | 4 | 4 | 4 | 3 | **24** | **Strong Lead** |
| 4 | **Truekeel** | Grounded, honest stability (anti-hype) | 5 | 4 | 4 | 4 | 3 | 4 | **24** | **Viable Lead** |
| 5 | **Coursewright** | Crafting a deliberate career course | 4 | 5 | 4 | 4 | 3 | 3 | **23** | **Viable (LMS note)** |
| 6 | **Kedgeway** | Moving deliberately onto a better course | 5 | 4 | 4 | 4 | 3 | 3 | **23** | **Viable (root adj.)** |
| 7 | **Keelstead** | Balanced keel + standing in good stead | 5 | 3 | 4 | 4 | 3 | 3 | **22** | **Viable (suffix adj.)** |
| 8 | **Moorline** | Anchoring + trajectory line | 4 | 4 | 3 | 3 | 4 | 4 | **22** | **Caution (Bekaert)** |
| 9 | **Periplus** | Classical coastal route log | 5 | 5 | 2 | 2 | 3 | 3 | **20** | **Caution (collisions)** |
| 10 | **Steadline** | Steadiness + line of progress | 3 | 4 | 2 | 2 | 4 | 4 | **19** | **Benchmark / Caution** |

*\*Provisional pending direct portal, registry, and registrar verification.*

---

## 4. Deep-Screen Analysis of Top Finalists

### 1. Faircourse (`26/30`) — Top Recommendation for Broad Appeal
- **Software / AI / HR / GitHub conflicts:** None found in public web search.
- **Observed non-tech / domain signals:** `faircourse.com` surfaced as a historical aftermarket/brokered listing (GoDaddy/Afternic); minor generic occurrences on `namestation.com` and Tasmanian parliament regional planning documents (`parliament.tas.gov.au`).
- **Fit & rationale:** Warmest, clearest, and most globally accessible name on the list. Directly encodes two core product promises: *fair, evidence-based evaluation* ("fair") and *long-term career direction* ("course"), without implying software engineering or resume spam.
- **Primary risk:** Aftermarket acquisition cost for `.com` (must check `.dev`, `.org`, `.app` availability and pricing).

### 2. Helmway (`24/30`) — Top Recommendation for Balanced Cleanliness
- **Software / AI / HR / GitHub conflicts:** None found.
- **Observed non-tech signals:** *The Helmway* (hotel restaurant in Newport; `experiencedtravellers.com`) and residential street names (*Helmway Cir*).
- **Fit & rationale:** Short, clean CLI ergonomics (`helmway`), confident navigation metaphor, zero observed tech/SaaS/trademark noise. Hospitality usage falls outside Nice Classes 9/35/42 (lower trademark likelihood, though local dining results will initially share search results).

### 3. Helmwright (`24/30`) — Top Recommendation for Editorial Craft Identity
- **Software / AI / HR / GitHub conflicts:** None found.
- **Observed trademark signals:** None surfaced in public search indexes.
- **Fit & rationale:** Pairs personal agency ("helm") with craft ("wright", like *shipwright* or *playwright*), avoiding the online-course ambiguity of `Coursewright`.
- **Trade-off:** `-lmwr-` consonant cluster is slightly harder to type/spell on first hearing internationally than `Faircourse` or `Helmway`.

### 4. Truekeel (`24/30`) — Best Anti-Hype / Accuracy-First Identity
- **Software / AI / HR / GitHub conflicts:** None found.
- **Phonetic / root adjacency:** `TrueCourse` (`truecourse-ai/truecourse`, testing/docs) and `Keelmark` (`keelmark.app`, maritime draft survey) — distinct compounds, low direct confusion risk.
- **Fit & rationale:** Immediately communicates groundedness, zero fabrication, and calm balance. Crisp two-syllable pronunciation (`true-keel`). Slightly nautical/abstract for first-time non-English-native students compared to `Faircourse`.

### 5. Coursewright (`23/30`)
- **Conflicts:** Zero exact tech/AI/HR/GitHub hits found.
- **Adjacency note:** `coursemark.in` and `CourseKeep` (`kenneylabs.com`) exist in e-learning/LMS. Tagline must make clear this is a career intelligence workspace, not a course marketplace.

### 6. Kedgeway (`23/30`)
- **Conflicts:** Zero exact hits found.
- **Adjacency note:** Root word **Kedge** is crowded in AI/infra (`kedge` GitHub agent supervisor, `openkedge.io`, `kedgeproject`). Requires brief onboarding explanation for "kedge" (anchor-warping maneuver).

### 7. Keelstead (`22/30`)
- **Conflicts:** Zero exact hits found.
- **Adjacency note:** Nearby `-stead` compounds exist (`steadmark.app`, `waystead.net`, `cairnsteadadvisory.com`). Solid backup option.

### 8. Moorline (`22/30`) — Caution
- **Conflicts:** Zero tech/career/GitHub hits found, **but** **MoorLine / ScanRope MoorLine** (`bekaert.com`) is a major established global industrial brand (synthetic deep-water ropes). Outside Classes 9/35/42, yet strong SEO dilution and attorney-review requirement.

### 9. Periplus (`20/30`) — Caution
- **Concrete collisions:** Open-source GitHub CLI + **npm package `periplus`** (`luisfagottani/periplus`), active AI learning app (`periplus.app`), and publishing trademark context (*Periplus Editions* surfaced via `indiafilings.com`). Eliminate unless strictly scoped and cleared.

### 10. Steadline (`19/30`) — Caution Benchmark
- **Concrete collisions:** *Steadline Limited* (UK Companies House), *Steadline Partners* (sales outsourcing & corporate training), *Steadline Studio / Steadline CRM* (`steadlinestudio.com`). Do **not** select without legal clearance.

*(Note: **Setline** surfaced no major brand hits, only git line-ending references, though it reads somewhat dry. **Foothold** carries cybersecurity attack-path connotations and GitHub/company collisions.)*

---

## 5. Eliminated Candidates Registry (Verified Collisions)

### 5.1 Direct Career / Recruiting / HR / Talent Collisions (Hard Reject)

| Candidate | Observed Conflict | Evidence / Source Signal |
|---|---|---|
| **Proofmark** | Verified recruiter profiles (India) & media authenticity | `proofmark.in`, `proofmark.it` |
| **Colophon** | Open-source job-search tracker w/ MCP + creative recruiting | `github.com/colophon-group/jobseek`, `colophon.contact` |
| **Muster** | AI HRMS + ATS + payroll platform (India) | `musterone.tech` |
| **Rung** | AI nursing career/resume app & AI CV builder | `tryrung.app`, `rungapp.co` |
| **Soundline** | Major global HR & overseas recruitment agency | `assignmentsabroadtimes.in`, `naukrigulf.com` |
| **Rhumb / Rhumbline** | Executive search/talent mapping + AI agent gateways | `rhumblgroup.com`, `rhumblineconsulting.com`, `rhumbline.ai`, `rhumbprotocol.dev` |
| **Talvyn** | Phonetic clash with *Talvin AI* recruiting voice screening + *Talvyn Labs* | `talvin.ai`, `tracxn.com`, `talvynlabs.com` |
| **Billet** | *Next Billet* career navigation CRM | `nextbillet.com` |
| **Oriel** | Official UK NHS recruiting portal + AI/MCP repos | `oriel.nhs.uk`, `github.com` |
| **Helmward** | *Helmward Leadership* (management/career coaching) + fintech app | `helmwardleadership.com`, `helmward.com` |
| **Korsa** | AI career SaaS branding, exam prep, multiple global TMs | `korsaprep.com`, `justia.com`, `dribbble.com` |
| **Whetstone** | AI interview/skill-prep sandbox + LLM testing plugins | GitHub (`whetstone` repos) |

### 5.2 Software, AI, GitHub, Registry & Trademark Collisions (Reject)

| Candidate | Conflict Category | Representative Evidence |
|---|---|---|
| **Chartline** | AI Trademark | `CHARTLINE AI` filing (`justia.com`) |
| **Fairhelm** | India software company | `fairhelmsystems.com` (Bangalore), `fairhelm.com` |
| **SteadMark** | Compliance SaaS | `steadmark.app`, `steadmark.net` |
| **Keelway** | AI agent partner + logistics | `keel-way.com`, `keelwaylogistics.com` |
| **Proofline** | GitHub PR/deployment verify | `proofline.sh`, `capterra.in` |
| **Cairnkeep / Cairnline** | AI harness / MCP server | `cairnkeep/cairnkeep`, `hecatehq/cairnline`, `cairnlinelabs.com` |
| **Craftline** | AI agents workspace SaaS | `craftline.ai`, `craftline.site`, `craftline.tech` |
| **Chartwright** | AI coding-agent chart skill | `m4bwav/chartwright`, `debabsah/chartwright` |
| **Portmark** | Freight AI + phonetic **Postmark** | `portmark.io`, `dbhq-uk/portmark`, `postmarkapp.com` |
| **Kedge** | AI agent supervisor / infra | `openkedge.io`, `kedgeproject`, GitHub |
| **Alidade** | Claude Code semantic map + k8s | `bellui.com`, GitHub |
| **Plumbline** | AI verification tools | `EmilioCarrion/plumbline`, `slopstopper/plumb-line` |
| **Tenon** | AI/GUI/Apache repos | `runforyou-ai/tenon`, GitHub |
| **Pelorus** | DORA metrics + AI desktop agent | `dora-metrics/pelorus`, `linuxserver/pelorus` |
| **Binnacle** | AI eng control plane | `it-bbox/binnacle`, `binnacle-app` |
| **Halyard** | AI platforms + Spinnaker | `usehalyard.ai`, `halyard-ai.com`, `spinnaker/halyard` |
| **Berth** | Multiple OSS dev tools | `0x666c6f/berth`, `berth-dev/berth`, `berthsoftware.com` |
| **Quire** | Major PM platform w/ AI/MCP | `quire.io` |
| **Wayfare** | AI apps & GitHub skill | `wayfare.ai`, `hnhiring.com`, GitHub |
| **Logline** | AI writing + OSS foundation | `tellok/logline`, `LogLine-Foundation` |
| **Backsight** | AI codebase cartographer | `nan0s7/backsight` |
| **Portolan** | MCP server + tech firms | `shortlink-org/portolan`, `portolantech.com` |
| **Stemma** | Data catalog (Teradata acq.) | `stemma.in`, `stemmaglobal.com` |
| **Selvedge** | MCP agent memory | `masondelan/selvedge` |
| **Caravel** | AI agent repos | `yy36295238/caravel-agent`, `caravel-tool/caravel` |
| **Waymark** | AI agent runtimes | Multiple GitHub libs |
| **Waystead** | AI life & goal planner | `waystead.net` |
| **Camber** | AI science cloud (GH Student Pack) | `cambercloud.com` |
| **Trestle** | OSS backend platforms | GitHub |
| **Draftline** | Local-first writing tool | `draftline.ink`, `draftlinetechnologies.com` |
| **Benchline** | Benchline MCP dev tools | `mcpmarket.com`, `benchlinesystems.com` |
| **Truecourse** | AI testing/docs | `truecourse-ai/truecourse` |
| **Keelmark** | Maritime draft survey app | `keelmark.app` |
| **Fathomline** | AI research agent + game | `getfathomline.com`, Steam |
| **Cairnstead** | IT/cloud consultancy | `cairnsteadadvisory.com` |
| **Portward** | GitHub AI org | `portward-ai` |
| **Clearcourse** | Major UK B2B software group | `clearcourse.co.uk` |
| **Chartway** | Credit union + tech TM | `chartway.com`, `trademarkia.com` |
| **Setcourse** | Construction planning SaaS | `setcourse.com` |
| **Merid** | Enterprise AI entities | `merid.net`, `meridtech.com` |
| **Markstead** | Digital evidence SaaS | `markstead.io` |
| **Vane** | AI search + `vane-ai` PyPI | `ItzCrazyKns/Vane`, `AstroVela/vane` |
| **Veyra / Kovara** | AI video/compute/software | `veyra-nrv.com`, `kovara.io`, `kovaragroup.com` |
| **Lintel / Corbel / Purlin** | Active 2025–2026 AI repos | GitHub, `usecorbel.tech` |
| **Cuesta** | Tech/AI consulting + college | `builtin.com`, `cuesta.edu` |
| **CourseKeep / CourseMark** | Digital courses / India edtech | `kenneylabs.com`, `coursemark.in` |
| **Sightmark** | Firearms optics brand | Brand mismatch |
| **Plumbway / Soundway** | Plumbing / music & tech | `plumbway.com`, `soundwayrecords.com`, `soundwaytechinc.com` |
| **Stead** | Software firms + *Steadwork* job board | `stead.global`, `steadsoftware.com`, GitHub |
| **Verimark** | Insecticide / consumer brand | `fmc.com`, `verimark.co.za` |
| **Azim** | Common personal given name | Weak platform distinctiveness |
| **Stelo** | Data replication SaaS | `stelodata.com` |
| **Chamfer** | Heavy CAD/3D verb collision | GitHub CAD libs |
| **Leadline / Waybill** | Homograph ambiguity / India GST e-Waybill | Ambiguous semantics |

*(Note: **"career-ops"™** is explicitly excluded — pending OEPM trademark filing by `career-ops-hq/career-ops` in Classes 9 & 42.)*

---

## 6. Verification Gaps & Explicit Follow-Up Clearance Checklist

**Unscreened candidates (search permission prompt timed out; retry if more options wanted):**
`Steadway`, `Berthline`, `Cairnmark`, `Rhumbway`, `Clearhelm`.

**Mandatory checks before approving ANY final name (e.g., `Faircourse`, `Helmway`, `Helmwright`, `Truekeel`, `Coursewright`):**

- [ ] **GitHub:** Exact organization availability (`github.com/<name>`) + repository exact/prefix search + CLI name collision check.
- [ ] **Package Registries:**
  - `crates.io/api/v1/crates/<name>` (and `<name>-cli`, `<name>-core`)
  - `registry.npmjs.org/<name>` (and `@<name>/cli`)
  - `pypi.org/pypi/<name>/json`
- [ ] **Live Domain Registrar Checks (WHOIS + pricing):** `.com`, `.dev`, `.org`, `.app`, `.io`, `.ai` (especially aftermarket quote vs. renewal cost for `faircourse.com`).
- [ ] **Official Trademark Portal Searches (Nice Classes 9, 35, and 42 + phonetic/wildcard variants):**
  - **IP India Public Search:** `https://tmrsearch.ipindia.gov.in/`
  - **WIPO Global Brand Database:** `https://branddb.wipo.int/`
  - **USPTO Trademark Search / TSDR:** `https://tmsearch.uspto.gov/`
- [ ] **Social Handles:** X, LinkedIn, Bluesky, YouTube, Mastodon.
- [ ] **Legal Review:** Qualified trademark counsel clearance before commercial use, sponsorship fundraising, or trademark filing.
- [ ] **Explicit Maintainer Approval:** No repository rename, remote URL change, crate rename, or public asset replacement may happen until signed off.

---

## 7. Representative Search Query Audit Trail

Over 30 web-search passes executed on `2026-12-20`, including:
- Single-word craft/navigation cluster: `Rhumb`/`Rhumbline`, `Alidade`, `Kedge`, `Cairnline`, `Proofmark`, `Plumbline`, `Tenon`, `Pelorus`, `Binnacle`, `Halyard`, `Quire`, `Colophon`, `Wayfare`, `Logline`, `Billet`, `Muster`, `Berth`, `Rung`, `Backsight`, `Portolan`, `Periplus`, `Cuesta`, `Foothold`, `Selvedge`, `Chamfer`, `Caravel`, `Vane`, `Azim`, `Stelo`, `Stead`, `Waymark`, `Camber`, `Trestle`, `Merid`.
- Architectural / coined cluster: `Talvyn`, `Cairnway`, `Verimark`, `Veyra`, `Kovara`, `Oriel`, `Lintel`, `Corbel`, `Purlin`, `Stemma`, `Charta`, `Waybill`, `Whetstone`, `Korsa`, `Merin`.
- Clean compound cluster (survivors & near-misses): `Steadline`, `Faircourse`, `Moorline`, `Leadline`, `Chartline`, `Sightmark`, `Truecourse`, `Helmway`, `Soundline`, `Draftline`, `Keelmark`, `Benchline`, `Fathomline`, `Portmark`, `Setline`, `Steadmark`, `Coursekeep`, `Coursemark`, `Keelway`, `Fairhelm`, `Proofline`, `Veriline`, `Craftline`, `Cairnkeep`, `Waystead`, `Helmward`, `Portward`, `Cairnstead`, `Chartway`, `Clearcourse`, `Courseward`, `Setcourse`, `Kedgeway`, `Plumbway`, `Soundway`, `Markstead`, `Coursewright`, `Chartwright`, `Helmwright`, `Truekeel`, `Keelstead`.
- Targeted trademark/registry follow-ups on `Periplus`, `Steadline`, `Faircourse`, `Chartline`, `Moorline`, `Helmway`, `Korsa`, `Portmark`, `Coursewright`, `Helmwright`, `Truekeel`, `Keelstead`, `Kedgeway`.
- Timed-out batch (NOT verified): `Steadway`, `Berthline`, `Cairnmark`, `Rhumbway`, `Clearhelm`.
