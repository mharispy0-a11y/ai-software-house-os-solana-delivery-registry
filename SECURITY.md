# Security Policy

## Status

This project is a hackathon prototype and has not been professionally audited.

Do not treat it as production-ready financial infrastructure.

---

## On-Chain Data Warning

All Solana account data is public.

Do not store:

- private client information
- API keys
- authentication tokens
- passwords
- private business documents
- private email content
- payment credentials

The current program stores only delivery proof metadata:

- project ID
- business name
- website URL
- repository URL
- status
- owner wallet
- creation timestamp

---

## Access Control

Delivery records are controlled by the owner wallet that created them.

The `update_status` instruction uses:

- PDA seeds based on owner wallet and project ID
- signer requirement
- `has_one = owner` ownership constraint

This prevents a random wallet from updating another owner’s delivery record.

---

## PDA Design

Delivery records use deterministic PDA seeds:

```text
delivery + owner wallet + project_id
```

This design prevents duplicate records for the same owner/project pair and makes the account address predictable for client apps.

---

## Account Size Controls

String fields are capped with fixed maximum lengths to avoid uncontrolled account size growth.

Recommended caps:

- `project_id`: 64 characters
- `business_name`: 100 characters
- `website_url`: 200 characters
- `repo_url`: 200 characters
- `status`: 32 characters

---

## Workflow Export Safety

The `workflows/` folder is intended for sanitized n8n JSON exports only.

Before committing workflow files:

- remove API keys
- remove OAuth credentials
- remove webhook secrets
- remove private email addresses if needed
- replace credentials with placeholders

Never commit `.env` files or n8n credential exports.

---

## Reporting Issues

For this hackathon project, open a GitHub issue in the public repository with:

- issue summary
- reproduction steps
- expected behavior
- actual behavior
- screenshots or logs if helpful

Do not include secrets, private keys, or credentials in GitHub issues.
