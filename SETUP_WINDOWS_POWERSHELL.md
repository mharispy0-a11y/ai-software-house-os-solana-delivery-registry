# Windows PowerShell Repository Setup Commands

Run these commands from the folder where you want to create the repo.

```powershell
mkdir ai-software-house-os-solana-delivery-registry
cd ai-software-house-os-solana-delivery-registry

git init

mkdir docs
mkdir demo
mkdir frontend
mkdir workflows
mkdir tests
mkdir programs
mkdir programs\ai_software_house_delivery_registry
mkdir programs\ai_software_house_delivery_registry\src

New-Item README.md -ItemType File
New-Item SECURITY.md -ItemType File
New-Item .gitignore -ItemType File
New-Item Anchor.toml -ItemType File
New-Item Cargo.toml -ItemType File
New-Item package.json -ItemType File
New-Item tsconfig.json -ItemType File
New-Item docs\architecture.md -ItemType File
New-Item workflows\README.md -ItemType File
New-Item workflows\.gitkeep -ItemType File
New-Item frontend\README.md -ItemType File
New-Item demo\README.md -ItemType File
New-Item programs\ai_software_house_delivery_registry\Cargo.toml -ItemType File
New-Item programs\ai_software_house_delivery_registry\src\lib.rs -ItemType File
New-Item tests\ai_software_house_delivery_registry.ts -ItemType File
```

After adding the file contents:

```powershell
git add .
git commit -m "Initial Solana delivery registry submission package"
git branch -M main
git remote add origin https://github.com/mharispy0-a11y/ai-software-house-os-solana-delivery-registry.git
git push -u origin main
```

After deploying to devnet, replace these placeholders everywhere:

```text
PASTE_PROGRAM_ID_HERE
PASTE_SOLANA_EXPLORER_LINK_HERE
PASTE_DEMO_VIDEO_LINK_HERE
```
