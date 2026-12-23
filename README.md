# 2026 NYC Healthcare Prices Open Dataset & Remote MCP Server

[![Live Price Finder](https://img.shields.io/badge/Live_App-PatientPrices.com-1d4ed8)](https://patientprices.com)
[![Remote MCP](https://img.shields.io/badge/MCP-Streamable_HTTP_(No_Auth)-059669)](https://patientprices.com/mcp-docs)
[![Data License: CC BY 4.0](https://img.shields.io/badge/Data_License-CC_BY_4.0-lightgrey.svg)](LICENSE-DATA)
[![Code License: MIT](https://img.shields.io/badge/Code_License-MIT-blue.svg)](LICENSE-CODE)

Open 2026 New York City healthcare price transparency dataset, hospital rankings, and zero-auth **Remote MCP Server** derived from **12,861,089+ official negotiated rate rows** across **138,621 verified NYC providers** (all **48 NYC acute-care hospitals** + **138,573** NYC clinics, urgent cares, freestanding imaging centers, surgery centers, labs, and physicians) and **8 major NYC insurers** (Aetna, Anthem/Empire BCBS, Cigna, UnitedHealthcare/Oxford, Fidelis Care, Oscar Health, Healthfirst, MetroPlusHealth) + NY Medicaid (`$0` OOP) + self-pay cash.

- **Interactive NYC Price Finder:** [https://patientprices.com](https://patientprices.com)
- **Full 2026 Data Report:** [I Parsed 12.8M Federal NYC Healthcare Price Files (3×–5.5× Markups)](https://patientprices.com/blog/nyc-hospital-markups-2026)
- **All 48 NYC Hospitals Ranked (Prices, Leapfrog Safety Grades & Wait Times):** [https://patientprices.com/hospitals](https://patientprices.com/hospitals)
- **58 NYC Head-to-Head Price Comparisons (`/vs`):** [https://patientprices.com/vs](https://patientprices.com/vs)
- **NYC Medical Bill & CPT Code Checker (8,997 live CPT codes):** [https://patientprices.com/cpt](https://patientprices.com/cpt)
- **Free NYC Medical Bill Dispute Letter & Phone Script Generator:** [https://patientprices.com/dispute](https://patientprices.com/dispute)
- **How to Dispute an Overpriced NYC Hospital Bill (2026 Playbook):** [https://patientprices.com/blog/how-to-dispute-nyc-hospital-bill-2026](https://patientprices.com/blog/how-to-dispute-nyc-hospital-bill-2026)
- **NYC Hospital Facility Fee (`G0463`) Deep Dive:** [https://patientprices.com/blog/nyc-hospital-facility-fee-g0463-trap](https://patientprices.com/blog/nyc-hospital-facility-fee-g0463-trap)
- **NYC ER Price Comparison Companion Site:** [https://ercompare.com](https://ercompare.com)
- **Free Embeddable Newsroom Widget:** [https://patientprices.com/embed](https://patientprices.com/embed)

![2026 NYC Independent Clinic vs. Hospital Markup Chart](charts/nyc-hospital-markup-2026.png)

### Popular Live 2026 NYC Comparisons
- **Hospitals:** [NYU Langone vs. Mount Sinai](https://patientprices.com/vs/nyu-langone-vs-mount-sinai) · [Bellevue vs. NYU Langone](https://patientprices.com/vs/bellevue-vs-nyu-langone) · [NYP vs. NYU Langone](https://patientprices.com/vs/nyp-weill-cornell-vs-nyu-langone) · [Maimonides vs. NYP Brooklyn Methodist](https://patientprices.com/vs/nyp-brooklyn-methodist-vs-maimonides)
- **Clinics vs. Hospitals:** [CityMD vs. NYC Hospital ER](https://patientprices.com/vs/citymd-vs-er) · [One Medical vs. Hospital PCP](https://patientprices.com/vs/one-medical-vs-hospital-pcp) · [Lenox Hill Radiology vs. Hospital MRI](https://patientprices.com/vs/lenox-hill-radiology-vs-hospital-mri) · [Quest vs. LabCorp](https://patientprices.com/vs/quest-vs-labcorp)
- **NYC Insurers (2026 TiC Rates):** [Aetna vs. UHC/Oxford](https://patientprices.com/vs/aetna-vs-unitedhealthcare-nyc) · [Aetna vs. Cigna](https://patientprices.com/vs/aetna-vs-cigna-nyc) · [EmblemHealth GHI vs. Anthem BCBS](https://patientprices.com/vs/emblemhealth-vs-anthem-nyc) · [Fidelis vs. Oscar NYSOH](https://patientprices.com/vs/fidelis-vs-oscar-nyc)

---

## Key 2026 NYC Findings (Open CSV Included)

All numbers below compare the **exact same CPT billing codes** on the same insurance plan (employer HDHP pre-deductible benchmark) across independent NYC facilities vs. NYC hospitals. Live auto-updating API: [`/api/index.csv`](https://patientprices.com/api/index.csv) · [`/api/index.json`](https://patientprices.com/api/index.json).

| Category | Service (CPT) | Independent NYC Median | NYC Hospital Median | Est. Savings | Hospital Markup |
|---|---|---:|---:|---:|---:|
| Physical Therapy | Initial Eval & Session (`97161` / `97110`) | **$239** | $1,311 | **$1,072** | **5.5×** |
| Urgent Care vs. ER | Sprained Ankle + X-Ray (`99283` / `73610`) | **$575** | $3,096 | **$2,521** | **5.4×** |
| Infusion Therapy | Biologic / IV Infusion (`96413`) | **$294** | $1,562 | **$1,268** | **5.3×** |
| Primary Care (Step 0) | New PCP + Baseline Labs & X-Ray (`99203` / `G0463`) | **$258** | $1,320 | **$1,062** | **5.1×** |
| Diagnostic Imaging | Knee MRI w/o Contrast (`73721`) | **$345** | $1,481 | **$1,136** | **4.3×** |
| GI / Endoscopy | Diagnostic Colonoscopy (`45378`) | **$1,035** | $3,385 | **$2,350** | **3.3×** |
| Mental Health | 60-Min Psychotherapy (`90837`) | **$214** | $612 | **$398** | **2.9×** |
| Diagnostic Imaging | Lumbar Spine MRI w/o Contrast (`72148`) | **$353** | $969 | **$616** | **2.7×** |

---

## Included Open Data Files (`data/`)

| File | Contents | Live Endpoint |
|---|---|---|
| [`data/nyc-healthcare-price-index-2026.csv`](data/nyc-healthcare-price-index-2026.csv) | Independent clinic vs. hospital 2026 NYC markup benchmarks across 12 services | `https://patientprices.com/api/index.csv` |
| [`data/nyc-healthcare-price-index-2026.json`](data/nyc-healthcare-price-index-2026.json) | Same benchmark dataset in structured JSON | `https://patientprices.com/api/index.json` |
| [`data/nyc-48-hospitals-2026.csv`](data/nyc-48-hospitals-2026.csv) | All 48 NYC acute-care hospitals: 2026 ER L4 (`99284`), ER L3 (`99283`), Lumbar MRI (`72148`), Colonoscopy (`45378`), Clinic Fee (`G0463`), Leapfrog grade, CMS stars, verified patient recommend %, avg ER wait | `https://patientprices.com/hospitals` |
| [`data/nyc-top-cpts-by-insurer-2026.csv`](data/nyc-top-cpts-by-insurer-2026.csv) | 26 high-volume CPT codes × 8 NYC insurers (Aetna, Anthem BCBS, Cigna, UHC/Oxford, Fidelis, Oscar, Healthfirst, MetroPlus) median contracted rates | `https://patientprices.com/cpt` |

---

## Connect the Free Remote MCP Server (Zero Auth, Streamable HTTP)

**Endpoint:** `https://patientprices.com/mcp`  
**Official MCP Registry:** `com.patientprices/nyc-healthcare-hospital-medical-bill-prices` · `com.patientprices/nyc-care`  
**Discovery Manifests:** [`/.well-known/mcp.json`](https://patientprices.com/.well-known/mcp.json) · [`/.well-known/mcp/server-card.json`](https://patientprices.com/.well-known/mcp/server-card.json) · [`/llms-full.txt`](https://patientprices.com/llms-full.txt)

### Available MCP Tools (4)
1. **`estimate_nyc_care_cost`** — Turn any plain-English symptom, condition, or ordered test + NYC insurance plan + ZIP into typical billing steps, HMO/PPO referral rules, wait times, booking links, and real out-of-pocket costs across all care settings.
2. **`check_nyc_medical_bill_cpt`** — Look up any of **8,997 live CPT/HCPCS codes** across all 8 NYC insurers, 48 NYC hospitals, and CMS Medicare NYC, and audit whether a billed amount is above NYC contracted medians.
3. **`list_nyc_insurance_plans`** — List all 63 supported NYC insurance plans (Commercial PPO/HDHP, NYSOH Exchange, EmblemHealth GHI CBP, NYSHIP Empire Plan, Essential Plan, Medicare, NY Medicaid, Cash).
4. **`search_nyc_providers`** — Search 138,621 verified active NYC facilities and clinicians by care setting and borough.

### Claude Desktop / Cursor / Windsurf Config
```json
{
  "mcpServers": {
    "patientprices-nyc": {
      "url": "https://patientprices.com/mcp"
    }
  }
}
```

### Quick `curl` Test (Audit a $2,400 NYC Lumbar MRI Bill)
```bash
curl -sS -X POST https://patientprices.com/mcp \
  -H "Content-Type: application/json" \
  -d '{
    "jsonrpc": "2.0",
    "id": 1,
    "method": "tools/call",
    "params": {
      "name": "check_nyc_medical_bill_cpt",
      "arguments": { "code": "72148", "billed_amount": 2400 }
    }
  }'
```

### Included Rust CLI Client (`cli/`)
```bash
cd cli
cargo run -- estimate "knee MRI" aetna-hdhp-hsa 11215
cargo run -- bill 72148 2400
cargo run -- plans Aetna
```

---

## Methodology & Data Sources
- **CMS Hospital Price Transparency MRFs (2026):** All 48 NYC acute-care hospitals across Manhattan, Brooklyn, Queens, the Bronx, and Staten Island.
- **Federal Payer Transparency-in-Coverage (TiC) MRFs (2026):** Multi-threaded streaming ingestion across Aetna, Anthem/Empire BCBS NY, Cigna, UnitedHealthcare/Oxford, Fidelis Care, Oscar Health, Healthfirst, and MetroPlusHealth.
- **Provider Registry & Quality:** CMS NPPES active NYC provider bulk registry (138,621 active NPIs A–Z), Leapfrog Hospital Safety Grades, and CMS Care Compare verified HCAHPS patient surveys.
- **Disclaimer:** Informational healthcare price transparency data only — not medical or legal advice. Call 911 in a life-threatening emergency.

## Citation & License
- Data in `data/` and charts in `charts/` are licensed under **CC BY 4.0** (`LICENSE-DATA`). Attribution: `PatientPrices.com (https://patientprices.com)`.
- CLI code in `cli/` is licensed under **MIT** (`LICENSE-CODE`).
