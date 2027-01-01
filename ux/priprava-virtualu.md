# Příprava virtuálů s AI klienty

Trvalý postup pro virtuály `windows11` a `ubuntu`, na kterých se testuje propojení BoxMyBot s agenty (instalace-a-start/S5 a další scénáře s MCP).

## Klienti

- **ubuntu** (uživatel `test`, automatické přihlášení, klíčenka s prázdným heslem):
  - Claude Desktop (beta) z oficiálního apt repozitáře Anthropic (`/etc/apt/sources.list.d/claude-desktop.list`), spuštění ikonou v docku nebo `claude-desktop --ozone-platform=wayland`.
  - ChatGPT/Codex (preview), oficiální .deb z odkazu na openai.com/codex, spuštění ikonou v docku nebo `chatgpt`.
  - Claude Code CLI `/home/test/.local/bin/claude`, Codex CLI `/usr/local/bin/codex` (PATH v `~/.bashrc`).
  - V docku připnuté Claude, ChatGPT a Terminál.
- **windows11** (uživatel `cml`, UAC zapnuté, nevypínat):
  - Claude Desktop z Microsoft Store (9P6K58THS811), ChatGPT/Codex z Microsoft Store (9PLM9XGG6VKS), Codex CLI (winget `OpenAI.Codex`), Claude Code CLI (`irm https://claude.ai/install.ps1 | iex`).
  - Na hlavním panelu připnuté Claude, ChatGPT/Codex a Terminál.
- Přihlašuje se Jarek, tester se nepřihlašuje.

## Pravidlo: MCP BoxMyBot vždy od nuly (Jarek, 1. 1. 2027)

Před každým testem propojení ověřím a zajistím, že BoxMyBot MCP je všude odpojené a odebrané:

- Claude Desktop: rozšíření `boxmybot.mcpb` odinstalované (Settings → Extensions), v nastavení Claude není žádný záznam boxmybot.
- ChatGPT/Codex: v `config.toml` (`~/.codex/config.toml`, resp. `C:\Users\cml\.codex\config.toml`) není blok `[mcp_servers.boxmybot]`.
- CLI: `claude mcp list` a `codex mcp list` neuvádějí boxmybot (jinak `claude mcp remove boxmybot`, `codex mcp remove boxmybot`).

Teprve potom testuji, aby se vždy ověřilo přidání od nuly. Po testu MCP zase odeberu, nebo se vrátím na snapshot.

Snapshot virtuálu se ukládá jen bez připojeného BoxMyBot MCP a až po Jarkově přihlášení do klientů.
