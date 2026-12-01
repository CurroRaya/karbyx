# Karbyx

[![License: GPL v3](https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg)](LICENSE)
[![Checks](https://github.com/CurroRaya/karbyx/actions/workflows/comprobar.yml/badge.svg?branch=main)](https://github.com/CurroRaya/karbyx/actions/workflows/comprobar.yml)

[Español](README.md) · **English**

**Your coding agent for macOS, with the models you run at home.**

You serve a model with llama.cpp (or Strata, LM Studio...), on the Mac itself or
on a PC on your network, and Karbyx connects to it: it reads your project, edits
it and runs commands, asking for permission (or not, if you prefer). The model
only thinks: the tools run on the Mac, and what it reads stays on your Mac or
your network, not in the cloud, unless you add
[something that goes out](#what-leaves-your-mac). It is a native app, written in
Rust and drawn by the GPU.

> **The app is in Spanish.** This page is a summary in English; the full
> documentation is the [Spanish README](README.md). Karbyx is an early version
> (0.2): it works and has tests, but it has been tried on few machines. Keep git
> up to date and read [what it protects](#what-it-protects-and-what-not) before
> giving it permissions.

![The Karbyx chat: a web search, a file edit and the model's answer](assets/chat.png)

| View | What it is |
|---|---|
| **Chat** (⌘L) | The Karbyx agent with your local models. It opens here. |
| **Mesa** (⌘E) | A board to run several tasks at once, with your local model, Claude Code, Codex CLI or Gemini CLI, each in its own copy of the project. |
| **Terminal** | A full GPU terminal, with panes, command blocks and your assistants' usage. |

Also:

- **Memory**: it remembers what you ask, about you or each project, and shows you
  every note before saving it.
- **Skills**: procedures in `SKILL.md` (the Claude Code format), yours or found
  with its search.
- **MCP servers**: tools from other programs and services, local or remote.
- **Internet**: it reads pages and, with a search engine on your own account,
  searches; it always shows you first what leaves your Mac.
- **Images**: paste a screenshot or drop an image, and a model that supports
  images sees it.
- **Preview**: opens the HTML or SVG the model writes (a game, a page, a drawing)
  in a window with no network.
- **Interrupt**: if you don't like what it does, type something else and press ↵.
- **Projects made for Claude Code or Codex**: it uses their `AGENTS.md` and
  `CLAUDE.md`, their commands and their subagents.

## Get started

**1. Install Karbyx on the Mac** (you need [Rust and the Xcode tools](#requirements)):

```bash
git clone https://github.com/CurroRaya/karbyx.git
cd karbyx
scripts/bundle.sh --install    # builds Karbyx.app and copies it to ~/Applications
```

**2. Start the model**, on the same Mac or on a PC on your network.

*On the same Mac* (Apple Silicon with enough memory for the model):

```bash
brew install llama.cpp
```

```bash
llama-server -m model.gguf --port 8080 -c 32768
```

It only listens on the Mac, so no key is needed. The address is `127.0.0.1:8080`.

*On a PC on your network*: open Karbyx, press **Conectar mi modelo** and copy the
command for your server (it carries a generated key). Run it on the PC; with
llama.cpp it looks like this:

```powershell
llama-server -m model.gguf --host 0.0.0.0 --port 8080 -c 32768 -ngl 99 --api-key KEY
```

If Windows asks about the firewall, allow private networks only. The address is
the PC's IP with the port (`192.168.1.50:8080`).

**3. Connect Karbyx**: press **Conectar mi modelo**, type the address and press ↵.

**4. Choose a folder** and ask for something.

**5. Optional:** to let it search the web, choose a search engine with your own
key (bottom left, **Buscador**). Reading pages works without one.

## Requirements

- **macOS 15 or newer**, Apple Silicon or Intel: the tests run on all of them on
  every change, and it is used daily on macOS 27 with Apple Silicon. Karbyx runs on a Mac; the
  model can be served on the same Mac or on any PC on your network.
- **A model server** with the OpenAI API. Tested with llama.cpp and Gemma 4 26B.
  The model must support **tools** to work in a folder or use the web, and
  **32k of context** or more is recommended.
- **Xcode command line tools**: `xcode-select --install`.
- **Rust 1.89 or newer**, from [rustup](https://rustup.rs) or Homebrew.

No Apple developer account is needed: Karbyx is built on your own Mac and signed
for it.

**With Homebrew**, instead of cloning: `brew install curroraya/karbyx/karbyx`
(it builds on your Mac, and Homebrew installs Rust if needed). Then link the app
to open it from Spotlight:
`ln -sf "$(brew --prefix karbyx)/Karbyx.app" ~/Applications/Karbyx.app`.

## Update

```bash
cd karbyx
git pull
scripts/bundle.sh --install
```

Quit Karbyx before and open it again after. Karbyx tells you in its sidebar when
a new version is out.

## Permissions

| Tool | What it does | Permission |
|---|---|---|
| `read`, `list`, `search`, `find` | Read and search the project | Free inside the folder |
| `edit`, `write` | Change or create a file | Asked, showing the diff |
| `bash` | Run a command in the folder, in the macOS sandbox | Asked |
| `skill` | Read a skill | Free |
| `agent` | Hand a task to a subagent | Free; what the subagent does is asked as usual |
| `fetch`, `web_search` | Read a web page, search the web | Always asked (*), except sites you allow |
| `server__tool` | Tools from your MCP servers | Always asked (*), except the ones you allow |
| `remember`, `forget`, `save_skill` | Change memory and skills | Always asked (*) |

(\*) Except in *Total* mode, which asks nothing.

Three modes: *Pregunta antes* (asks), *Automático* (edits in the folder and runs
in the sandbox without asking; anything beyond that is asked) and *Total*
(asks nothing: use it with care).

## Projects made for Claude Code or Codex

| In the project | What Karbyx does |
|---|---|
| `AGENTS.md` and `CLAUDE.md` at the root | Reads both at the start, as project notes. |
| `@path` inside them | Adds that file, and the ones it imports (up to 5 levels). |
| `AGENTS.md` or `CLAUDE.md` in a subfolder | Gives it to the model the first time it reads or changes something there. |
| `.claude/commands/<name>.md` | Commands, used with `/name`, with `$ARGUMENTS` and `$1`, `$2`... |
| `.claude/agents/<name>.md` | Subagent types, with their instructions and tools. |

**Subagents**: the model can hand part of the work to another instance of itself,
with a fresh context, that works on its own and returns a report. They run one
after another with your same model, so with a local model a task with subagents
is slower. Nothing from outside the project is used, nor files that usually hold
keys.

## What it protects and what not

- Commands run in the **macOS sandbox** (except the ones you allow outside it, or
  in *Total*): no network, no other apps, no usual secrets (`~/.ssh`, `~/.aws`,
  keychain...), writing only to the folder, a build cache and a temp folder.
  The rest of your files can be read.
- The connection to the model server is **plain HTTP**. On the same Mac it never
  leaves it; with a PC, use it on your network or a VPN, never open the port to
  the internet, and always set a key.
- Servers, keys and conversations are stored unencrypted in
  `~/Library/Application Support/karbyx`, readable only by you.
- A **web page** can carry text written to fool the model. Everything it does
  afterwards is still asked as usual; in *Total*, not.
- The **preview** runs the model's JavaScript with no network and no access to
  your files.

## What leaves your Mac

On its own, Karbyx only talks to your model server and, when it opens, asks
GitHub whether there is a new version (turn it off with `check_updates = false`
in `~/.config/karbyx/karbyx.toml`). Everything else happens only if you do it,
add it or allow it:

| When | Where | What |
|---|---|---|
| When Karbyx opens | `api.github.com` | That you ask for the latest release; nothing else |
| If the model reads a page | That address | The whole address (shown first) |
| If the model searches the web | The search engine you choose, with your key | What it searches (shown first) |
| With an MCP server | That service or program | What the model sends it (shown first, unless you allowed that tool) |
| In *Total* mode | Wherever the model decides | It can run anything with network, without showing it first |
| If you use Claude Code, Codex CLI or Gemini CLI | Their provider | Whatever that assistant does, with its account |

## Contributing

Contributions are welcome: bugs, ideas, docs or code. Issues and pull requests
in English or Spanish are fine. Read [CONTRIBUTING.md](CONTRIBUTING.md) and
report security problems privately ([SECURITY.md](SECURITY.md)). Changes per
version: [CHANGELOG.md](CHANGELOG.md).

## License

Copyright (C) 2026 Francisco José Raya García (Curro) and the Karbyx contributors.

This program is free software: you can redistribute it and/or modify it under the
terms of the **GNU General Public License** as published by the Free Software
Foundation, either version 3 of the License, or (at your option) any later
version. It is distributed WITHOUT ANY WARRANTY. See [LICENSE](LICENSE).
