# Limusc

**Limusc** (*Libre / Linux Music Client*) es un cliente nativo y ligero de música para **Plex** en Linux, construido con **Tauri v2 + Rust + Svelte 5 + Tailwind CSS v4**. Diseñado para gestores de ventanas *tiling* (Sway, Hyprland, i3), con reproducción **gapless real** mediante `libmpv` sobre **PipeWire**, control explícito de descargas locales en **SQLite** y temas adaptativos (**Camaleón** y **Custom**) en modo **Dark** / **Light**.

## Características

- **Autenticación y descubrimiento Plex:** Login mediante PIN/OAuth contra `plex.tv`, descubrimiento de servidores priorizando conexiones locales directas, navegación por Biblioteca / Artistas / Álbumes / Playlists, búsqueda global y reporte de estado `/:timeline` para *scrobbling*.
- **Motor de audio *gapless* 100% en Rust (`libmpv2`):**
  - *Direct Play* sin transcodificación innecesaria (FLAC, MP3, OGG, ALAC, etc.).
  - Pre-carga en RAM de las siguientes pistas (`gapless-audio=yes`, `prefetch-playlist=yes`, `cache-on-disk=no`).
  - Salida nativa compatible con **PipeWire** (`ao=pipewire,pulse,alsa`).
  - Restaura `LC_NUMERIC=C` tras inicializar GTK y desactiva DMA-BUF en WebKitGTK para máxima estabilidad en Linux.
  - **Sin etiquetas `<audio>` en el WebView.**
- **Descargas explícitas (modelo híbrido):**
  - Descarga manual de álbumes, pistas o playlists desde el `Part.key` original.
  - Persistencia en **SQLite** (`~/.local/share/limusc/limusc.db`).
  - Resolución automática al reproducir: usa `file://...` si el `ratingKey` está descargado localmente, o *Direct Play* desde Plex si no.
  - Interruptor global **Solo Offline**.
- **Interacción y cola de reproducción:**
  - **Clic izquierdo:** acción directa (entrar al álbum/playlist o reproducir la pista).
  - **Clic derecho:** menú contextual con *Ver pistas*, *Reproducir*, *Reproducir siguiente*, *Agregar a la cola*, *Descargar offline* y *Quitar copia local*.
  - **Drag & Drop por puntero:** arrastra álbumes, pistas o playlists hacia *Siguiente en cola* (sin selección de texto).
  - **Reordenar y limpiar la cola:** handle de arrastre, botones `↑`/`↓`, `×` para quitar y botón *Limpiar* sincronizados con el pre-buffer en RAM de `libmpv`.
- **Integración nativa con Linux:**
  - **MPRIS2 vía D-Bus** (`org.mpris.MediaPlayer2.limusc`) para teclas multimedia y `playerctl`.
  - Caché ligero en disco únicamente para miniaturas de carátulas servidas con `convertFileSrc`.
- **Temas y Mini-Player:**
  - **Apariencia general:** **Dark** / **Light** (en *Ajustes*).
  - **Camaleón:** extrae 3 tonos saturados de la portada en reproducción con ajuste de contraste WCAG automático.
  - **Custom:** selector de colores (*Acento*, *Secundario*, *Terciario*) y presets rápidos.
  - Redimensionado limpio a modo **Mini-Player** (`Ctrl+M` o ventana `< 480px`).

### Exclusiones explícitas

- No incluye funciones propietarias de Plexamp (*Sonic Analysis*, radios sónicas, *Sweet Fades*, ecualizador paramétrico complejo ni receptor *Plex Cast*).
- No realiza caché predictiva automática de audio en disco.

## Atajos de teclado

| Atajo | Acción |
| --- | --- |
| `Ctrl+K` | Abrir / cerrar Paleta de comandos |
| `/` | Abrir búsqueda rápida en la paleta |
| `j` / `k` | Mover selección en listas y cuadrículas |
| `Enter` | Abrir álbum o reproducir pista seleccionada |
| `Space` | Pausar / reanudar reproducción |
| `d` | Descargar o eliminar copia local del elemento seleccionado |
| `Ctrl+M` | Alternar modo Mini-Player |
| `Esc` | Cerrar paleta/menú, cancelar arrastre o volver desde el detalle |

## Arquitectura

```text
├── src-tauri/src/
│   ├── plex_api/          # OAuth PIN, descubrimiento, biblioteca y /:timeline
│   ├── audio_engine/      # libmpv2 (gapless + PipeWire) y stub (--no-default-features)
│   ├── download_manager/  # Descargas asíncronas desde Part.key + caché de carátulas
│   ├── db/                # Esquema SQLite y repositorio local (~/.local/share/limusc)
│   ├── mpris/             # Servidor D-Bus MPRIS2 (org.mpris.MediaPlayer2.limusc)
│   ├── commands/          # Comandos IPC #[tauri::command]
│   ├── error.rs           # Errores tipados serializables
│   ├── models.rs          # Tipos compartidos Rust ↔ TypeScript
│   └── lib.rs / main.rs   # Arranque de Tauri v2
└── src/
    ├── app.css            # Tokens Limusc (Dark/Light) y estilos Tailwind v4
    ├── App.svelte         # Orquestación de vistas, eventos, atajos e IPC
    └── lib/
        ├── api/           # Invocación de comandos y suscripción a eventos Tauri
        ├── stores/        # Estado reactivo Svelte 5 (incl. drag y theme)
        ├── types/         # Interfaces TypeScript espejo de models.rs
        ├── utils/         # Extracción HSL saturada y formateo técnico
        └── components/    # TopBar, Sidebar, LibraryGrid, AlbumDetail, QueuePanel, ActionMenu, DragGhost, PlayerBar, MiniPlayer, CommandPalette, AuthScreen, SettingsView
```

## Requisitos del sistema (Linux)

### Arch / CachyOS
```bash
sudo pacman -S mpv webkit2gtk-4.1 pkgconf
```

### Fedora
```bash
sudo dnf install mpv-libs-devel webkit2gtk4.1-devel gtk3-devel libayatana-appindicator-gtk3-devel librsvg2-devel dbus-devel pkgconf-pkg-config
```

### Debian / Ubuntu
```bash
sudo apt install libmpv-dev libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev libdbus-1-dev pkg-config
```

> `libmpv` es necesario para compilar con la feature por defecto `mpv`. En máquinas sin `libmpv` instalado puedes compilar y correr pruebas con `--no-default-features`.

## Desarrollo y verificación

```bash
# Instalar dependencias frontend
npm install

# Ejecutar aplicación en modo desarrollo
npm run tauri dev

# Verificar frontend (TypeScript + Svelte 5 + Vite)
npm run check
npm run build

# Verificar y probar backend Rust (con libmpv instalado)
cd src-tauri && cargo check && cargo test

# Verificar y probar backend Rust (sin libmpv)
cd src-tauri && cargo check --no-default-features && cargo test --no-default-features
```

## Licencia

Distribuido bajo licencia [MIT](LICENSE).
