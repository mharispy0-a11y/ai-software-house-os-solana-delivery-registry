# Architecture

## Project Name

AI Software House OS — Solana Delivery Registry

## Short Description

A Solana Anchor program that stores delivery proof records for AI-generated websites created by an automated AI Software House pipeline.

---

## High-Level Architecture

```text
Client / Judge / Demo User
        |
        v
Website Request Form
        |
        v
n8n Automation Layer
        |
        +--> Normalize Intake
        +--> Missing Info + Approval Gate
        +--> Human Approval Router
        +--> Industry Research Agent
        +--> Structure Strategist
        +--> Designer Agent
        +--> HTML Validator
        +--> Deployment Agent
        +--> Email Reply Delivery
        |
        v
GitHub Repository + GitHub Pages Website
        |
        v
Solana Delivery Registry
```

---

## Existing Working Demo

The AI Software House OS already generated and deployed the following demo website:

- Live website: https://mharispy0-a11y.github.io/novamint-x2ajtw/
- Generated website repo: https://github.com/mharispy0-a11y/novamint-x2ajtw

---

## Why Solana Is Used

The off-chain pipeline can generate, validate, deploy, and email websites. Solana adds a verifiable public registry for delivery events.

Instead of only saying “the AI delivered the website,” the system can create a public on-chain delivery record containing:

- project identifier
- delivered website URL
- source repository URL
- delivery status
- owner wallet
- timestamp

This gives judges, clients, and future dashboards a public proof layer.

---

## Solana Program Design

### Program

`ai_software_house_delivery_registry`

### Framework

Anchor

### Main Account

`DeliveryRecord`

### PDA Seeds

```text
b"delivery"
owner.key()
project_id.as_bytes()
```

### Instructions

#### `initialize_delivery`

Creates a new delivery record.

Used when a generated website is ready to be registered.

#### `update_status`

Updates delivery status after validation, deployment, email delivery, or client approval.

---

## Delivery Record Lifecycle

```text
generated
   |
   v
validated
   |
   v
deployed
   |
   v
delivered
   |
   v
client_approved
```

Other possible states:

```text
revision_requested
failed_validation
deployment_failed
```

---

## Integration Plan With n8n

A future n8n node or webhook step can call a small backend/API script that signs Solana transactions.

Recommended integration sequence:

1. Deployment Agent creates GitHub repo and GitHub Pages URL.
2. HTML Validator confirms quality score and required files.
3. Solana transaction calls `initialize_delivery`.
4. Email Reply Delivery sends website URL to client.
5. Solana transaction calls `update_status` with `delivered`.
6. Dashboard reads delivery record from Solana.

---

## Data Boundary

The Solana program stores public proof metadata only.

Private workflow logic, AI prompts, API credentials, email tokens, and client-sensitive content stay off-chain.

---

## Future Architecture

Potential upgrades:

- client dashboard
- wallet-based project ownership
- delivery milestone tracking
- on-chain approval status
- IPFS/Arweave snapshots of generated sites
- payment escrow integration
- AI agent audit trail
- multi-service project registry for full-stack, ML, data science, CMS, and LMS projects
