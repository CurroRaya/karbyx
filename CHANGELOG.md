# Cambios

## Sin publicar

- **Imágenes** en el chat: pega una captura o arrastra una imagen, y el modelo
  la ve (si admite imágenes).
- El CI prueba también en Mac Intel y en macOS 15.
- Avisa cuando hay una **versión nueva** (se puede apagar con `check_updates`).
- Se instala también con **Homebrew**: `brew install curroraya/karbyx/karbyx`.
- **README en inglés** (`README.en.md`), un resumen; la documentación completa sigue en español.

## 0.2.0 — 2026-12-01

- Usa lo que prepara un proyecto para Claude Code o Codex: `AGENTS.md` y
  `CLAUDE.md` (los dos, con sus `@ruta`, y los de cada subcarpeta), las órdenes
  de `.claude/commands/` y los **subagentes** de `.claude/agents/`.
- El modelo puede **encargar** tareas a subagentes, con el contexto limpio y los
  mismos permisos.
- El modelo puede ir en el mismo Mac: el botón pasa a llamarse *Conectar mi
  modelo*.

## 0.1.0 — 2026-11-26

Primera versión pública.

- **Internet** en el chat: leer páginas y buscar con un buscador de tu cuenta
  (Tavily, Brave o SearXNG), que se elige en la app; siempre preguntando antes.
- **Copiar y la fecha** debajo de cada mensaje tuyo y de cada respuesta, con lo
  que tardó.
- El modelo sabe **qué día es** y busca lo reciente en vez de contestar de
  memoria.
- Un mensaje nuevo mientras trabaja lo **interrumpe** y entra al momento (⌘↵: al
  acabar).
- **Ver** los bloques de HTML o SVG en una ventana propia, sin red.
- **Chat** con modelos locales (llama.cpp y otros servidores con la API de OpenAI):
  lee, busca, edita y ejecuta en tu carpeta, con tres modos de permisos (*Pregunta
  antes*, *Automático* y *Total*) y los comandos en el sandbox de macOS.
- Las conversaciones se guardan, se pueden continuar y se resumen al alargarse.
- **Memoria** y **habilidades** (`SKILL.md`), con buscador.
- **Servidores MCP**, en el Mac o remotos, con buscador en el registro oficial e
  inicio de sesión.
- **Mesa**: varias tareas a la vez, con tu modelo, Claude Code, Codex CLI o Gemini
  CLI, cada una en su worktree; se verifican, se revisan y se fusionan.
- **Terminal** por GPU con paneles, bloques de comandos y búsqueda.
- **Consumo** de los asistentes, en la app y con `karbyx-usage`.
