# AI Software House OS — Solana Delivery Registry

A Solana-powered delivery proof registry for an AI Software House automation system.

This project connects an existing AI website generation pipeline with a minimal on-chain Solana registry. The off-chain system generates and deploys client websites. The Solana program records proof that a generated website was delivered by storing a delivery record on-chain.

---

## Repository

**Public GitHub repo:**  
https://github.com/mharispy0-a11y/ai-software-house-os-solana-delivery-registry

---

## Existing Live Demo

The AI Software House OS already generated and deployed this demo website:

**Live generated website demo:**  
https://mharispy0-a11y.github.io/novamint-x2ajtw/

**Generated website GitHub repo:**  
https://github.com/mharispy0-a11y/novamint-x2ajtw

---

## Solana Program Status

**Network:** Solana Devnet  
**Program ID:** `PASTE_PROGRAM_ID_HERE`  
**Solana Explorer:** `PASTE_SOLANA_EXPLORER_LINK_HERE`

> Important: The Solana program should not be considered deployed until the real devnet Program ID and Solana Explorer link are pasted above.

---

## Demo Video

**Demo video link:** `PASTE_DEMO_VIDEO_LINK_HERE`

---

## Problem

AI-generated websites can be delivered through normal Web2 infrastructure, but the delivery event itself is usually private, editable, and easy to dispute. A client, judge, or auditor cannot easily verify that a specific generated website was delivered at a specific time by a specific wallet.

This project adds a Solana registry layer to the AI Software House OS pipeline.

---

## Solution

The Solana Delivery Registry stores delivery records on-chain. Each delivery record represents proof that an AI-generated website was produced and delivered.

Each record stores:

- `project_id`
- `business_name`
- `website_url`
- `repo_url`
- `status`
- `owner`
- `created_at`
- `bump`

The delivery record is stored in a PDA derived from:

```text
delivery + owner wallet + project_id
```

This makes every delivery record deterministic, owner-linked, and unique per project.

---

## Core Solana Instructions

### 1. `initialize_delivery`

Creates a new delivery record account.

Inputs:

- `project_id`
- `business_name`
- `website_url`
- `repo_url`
- `status`

The signer becomes the owner of the delivery record.

### 2. `update_status`

Updates the status of an existing delivery record.

Only the original owner wallet can update the record because the PDA seeds and `has_one = owner` constraint enforce ownership.

Example statuses:

- `generated`
- `validated`
- `deployed`
- `delivered`
- `revision_requested`

---

## Architecture

```text
Website Request Form
        |
        v
n8n Intake Workflow
        |
        v
Industry Research Agent
        |
        v
Structure Strategist
        |
        v
Designer Agent
        |
        v
HTML Validator
        |
        v
Deployment Agent -> GitHub Pages Website
        |
        v
Email Reply Delivery
        |
        v
Solana Delivery Registry
```

The current demo already proves the website generation and deployment side. The Solana program adds public delivery proof.

Full architecture details are in [`docs/architecture.md`](docs/architecture.md).

---

## Folder Structure

```text
ai-software-house-os-solana-delivery-registry/
├── Anchor.toml
├── Cargo.toml
├── README.md
├── SECURITY.md
├── .gitignore
├── docs/
│   └── architecture.md
├── demo/
│   └── README.md
├── frontend/
│   └── README.md
├── workflows/
│   ├── README.md
│   └── .gitkeep
├── programs/
│   └── ai_software_house_delivery_registry/
│       ├── Cargo.toml
│       └── src/
│           └── lib.rs
└── tests/
    └── ai_software_house_delivery_registry.ts
```

---

## Requirements Mapping

| Hackathon Requirement | Status |
|---|---|
| Project name and short description | Included |
| Unique Solana program written in Rust | Included |
| Anchor framework | Included |
| Devnet deployment address in README | Placeholder included |
| Public GitHub repo | URL included |
| README and setup instructions | Included |
| Demo video link | Placeholder included |
| Live demo link | Included |
| Security notes | Included |
| n8n workflow exports | Folder included |

---

## Prerequisites

Install these before building or deploying:

- Git
- Rust
- Solana CLI
- Anchor CLI
- Node.js
- Yarn or npm

For Windows users, Anchor development is usually smoother inside WSL Ubuntu or GitHub Codespaces. The repository files can be created with Windows PowerShell, but the Solana build/deploy process should be done in an environment where Solana CLI and Anchor CLI work correctly.

---

## Setup

Clone the repository:

```bash
git clone https://github.com/mharispy0-a11y/ai-software-house-os-solana-delivery-registry.git
cd ai-software-house-os-solana-delivery-registry
```

Install JavaScript dependencies:

```bash
npm install
```

Set Solana CLI to devnet:

```bash
solana config set --url devnet
```

Create or select a wallet:

```bash
solana-keygen new
solana address
```

Request devnet SOL:

```bash
solana airdrop 2
```

Build the Anchor program:

```bash
anchor build
```

Run local tests:

```bash
anchor test
```

Deploy to devnet:

```bash
anchor deploy --provider.cluster devnet
```

After deployment, copy the generated Program ID and replace these placeholders:

```text
PASTE_PROGRAM_ID_HERE
PASTE_SOLANA_EXPLORER_LINK_HERE
```

Also update:

- `declare_id!(...)` in `programs/ai_software_house_delivery_registry/src/lib.rs`
- `[programs.devnet]` in `Anchor.toml`
- Program ID section in this README

---

## Devnet Explorer Format

After deployment, use a Solana Explorer link like this:

```text
https://explorer.solana.com/address/YOUR_PROGRAM_ID?cluster=devnet
```

Replace the README placeholder with the real link.

---

## n8n Workflow Exports

Place exported n8n workflow JSON files inside:

```text
workflows/
```

Recommended exports:

- `website-intake-workflow.json`
- `industry-research-agent.json`
- `structure-strategist.json`
- `designer-agent.json`
- `html-validator.json`
- `deployment-agent.json`
- `email-delivery-workflow.json`

Do not commit private API keys, credentials, tokens, or production secrets.

---

## Frontend / Demo

This repo references the existing generated website demo:

- Live site: https://mharispy0-a11y.github.io/novamint-x2ajtw/
- Source repo: https://github.com/mharispy0-a11y/novamint-x2ajtw

A future version can include a dedicated dashboard that reads and writes Solana delivery records directly from the browser.

---

## Security Notes

This is a hackathon prototype. It is not audited.

Security considerations:

- Do not store private client data on-chain.
- Do not store API keys or secrets in workflow exports.
- Delivery record updates are restricted to the original owner wallet.
- PDA seeds prevent arbitrary overwriting of another owner’s delivery records.
- URLs are stored as public data and should not contain sensitive tokens.
- String lengths are capped to control account size.

See [`SECURITY.md`](SECURITY.md) for details.

---

## Future Scope

This registry can grow into a full AI Software House operating system with:

- Full-stack app delivery tracking
- AI-generated website delivery proof
- CMS/LMS project tracking
- Client approval records
- Milestone-based delivery states
- On-chain invoice references
- Data analytics project delivery records
- ML/AI model deployment records
- Agentic AI workflow audit trails
- Dashboard for clients and judges

---

## Submission Notes

Before final submission, replace:

```text
PASTE_PROGRAM_ID_HERE
PASTE_SOLANA_EXPLORER_LINK_HERE
PASTE_DEMO_VIDEO_LINK_HERE
```

Do not submit the repo with fake deployment claims. If the Solana program is not deployed yet, keep the deployment status honest and clearly marked as pending.
