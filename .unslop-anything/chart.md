# Limusc — Brand & Review Chart

## Project & Platform
- **App:** Limusc (*Libre / Linux Music Client*) — native lightweight Linux music client supporting **Plex + Jellyfin** simultaneously.
- **Stack:** Tauri v2 (WebKitGTK on Linux) + Rust (`libmpv2` over PipeWire, SQLite, MPRIS2 D-Bus) + Svelte 5 + Tailwind CSS v4 + TypeScript.
- **Target environment:** Linux tiling window managers (Sway, Hyprland, i3), borderless window (`decorations: false`), keyboard-first workflow (`Ctrl+K`, `Ctrl+M`, `/`, `Space`, `j`/`k`, `Enter`, `d`, `Esc`).
- **Responsive breakpoints:**
  - Full desktop: `>= 1024px` (sidebar + main + docked queue panel).
  - Split-pane tiling: `480px–1023px` (compact TopBar actions below `md`, overlay queue drawer below `lg`).
  - Mini-Player: `< 480px` or `Ctrl+M` toggle.

## Brand Identity & Design Rules
- **Themes (exclusively in Ajustes):**
  - General scheme: **`Dark`** (slate `#121417`–`#313742`) and **`Light`** (crisp slate `#F4F6F8`–`#FFFFFF`).
  - Mode: **`Camaleón`** (saturated dominant tones extracted from active cover art) and **`Custom`** (user colors + presets). Do **not** re-add a `Sistema` theme mode.
- **Typography:** Local `@fontsource` fonts — `Manrope` (display/headings), `Commissioner` (body/UI), `Spline Sans Mono` (`tabular-nums` for times, codecs, shortcuts, technical status).
- **Elevation & geometry:** Flat tonal layers with `1px` hairlines (`--outline-variant`), `2px–4px` radii (`6px` on dialogs/menus), **no `backdrop-blur`** (WebKitGTK performance).
- **Strict audio rule:** Zero `<audio>` tags in `src/`. All playback lives in Rust (`libmpv`).
- **Interaction model:** Left-click directly opens/plays; right-click opens custom `ActionMenu` (native menu preserved on editable inputs, textareas, selects, contenteditable, and links); pointer drag-and-drop into queue without text selection.

## Accepted Detector Waivers
- `src/lib/components/Sidebar.svelte`: connection status dot paired with explicit `Sync: ...` text label.
- `src/lib/components/QueuePanel.svelte`: RAM prefetch indicator dot paired with `title` tooltip and `sr-only` text (`Pre-cargada en RAM`).

## Standing Review Scope
- `src/App.svelte`
- `src/app.css`
- `src/lib/components/*`
- `src/lib/stores/library.svelte.ts`
