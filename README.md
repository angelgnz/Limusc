# Limusc

**Limusc** (*Libre / Linux Music Client*) es un cliente nativo y ligero de música para **Plex** y **Jellyfin** en Linux, construido con **Tauri v2 + Rust + Svelte 5 + Tailwind CSS v4**. Diseñado para gestores de ventanas *tiling* (Sway, Hyprland, i3), con reproducción **gapless real** mediante `libmpv` sobre **PipeWire**, control explícito de descargas locales en **SQLite** y temas adaptativos (**Camaleón** y **Custom**) en modo **Dark** / **Light**.

![Limusc — Vista de Biblioteca](docs/screenshots/01-library.png)

## Capturas

### Vistas principales

| Álbumes | Detalle del álbum en reproducción |
| --- | --- |
| ![Álbumes](docs/screenshots/02-albums.png) | ![Detalle del álbum](docs/screenshots/03-album-detail.png) |

### «En reproducción» — Visualizaciones y tema Camaleón adaptativo

Cada visualización adapta en tiempo real los colores de la interfaz (y del cassette) a la portada del álbum en reproducción:

| Portada *(The Beatles — Yellow Submarine)* | Disco giratorio *(Julieta Venegas — Bueninvento)* | Cassette *(Paté de Fuá — Boquita pintada)* |
| --- | --- | --- |
| ![En reproducción — Portada](docs/screenshots/04-now-playing-cover.png) | ![En reproducción — Disco giratorio](docs/screenshots/05-now-playing-disc.png) | ![En reproducción — Cassette](docs/screenshots/06-now-playing-cassette.png) |

### Búsqueda rápida, atajos y ajustes

| Búsqueda rápida (`Ctrl+K` / `/`) | Guía de atajos (`?`) | Ajustes |
| --- | --- | --- |
| ![Búsqueda rápida](docs/screenshots/07-search.png) | ![Guía de atajos](docs/screenshots/08-shortcuts.png) | ![Ajustes](docs/screenshots/09-settings.png) |

## Características

- **Soporte nativo y simultáneo para Plex y Jellyfin:**
  - **Plex:** Login mediante PIN/OAuth contra `plex.tv`, descubrimiento de servidores priorizando conexiones locales directas y reporte de estado `/:timeline` para *scrobbling*.
  - **Jellyfin:** Conexión mediante usuario/contraseña o **Quick Connect**, con reporte de estado de reproducción.
  - **Biblioteca unificada:** Ambos servicios pueden permanecer conectados a la vez, con filtro por origen (*Todos* / *Plex* / *Jellyfin*), navegación por Biblioteca / Álbumes / Artistas / Playlists, búsqueda global y cola *gapless* combinada.
- **Motor de audio *gapless* 100% en Rust (`libmpv2`):**
  - *Direct Play* sin transcodificación innecesaria (FLAC, MP3, OGG, ALAC, etc.).
  - Pre-carga en RAM de las siguientes pistas (`gapless-audio=yes`, `prefetch-playlist=yes`, `cache-on-disk=no`).
  - Salida nativa compatible con **PipeWire** (`ao=pipewire,pulse,alsa`).
  - Restaura `LC_NUMERIC=C` tras inicializar GTK y desactiva DMA-BUF en WebKitGTK para máxima estabilidad en Linux.
  - **Sin etiquetas `<audio>` en el WebView.**
- **Descargas explícitas (modelo híbrido):**
  - Descarga manual de álbumes, pistas o playlists en su formato original (`Part.key` en Plex o *Direct Play* en Jellyfin).
  - Persistencia en **SQLite** (`~/.local/share/limusc/limusc.db`).
  - Resolución automática al reproducir: usa `file://...` si el `ratingKey` está descargado localmente, o *Direct Play* desde Plex o Jellyfin si no.
  - Interruptor global **Solo Offline**.
- **Búsqueda rápida y comandos `/` (`Ctrl+K` o `/`):**
  - Muestra resultados combinados de **artistas**, **álbumes**, **canciones** y **playlists** (también en modo *Solo sin conexión*); al seleccionar un artista abre sus álbumes y al seleccionar un álbum abre su detalle.
  - **Filtros por tipo:** `/artist` (`/artists`), `/albums`, `/songs` (`/tracks`), `/playlists` para mostrar únicamente la categoría elegida (con búsqueda opcional a continuación, ej. `/albums yellow`).
  - **Comandos de acción:** `/settings`, `/?`, `/now`, `/library`, `/downloads`, `/queue`, `/mini` y `/offline` con autocompletado mediante `Tab` / `Enter`.
- **Interacción y cola de reproducción:**
  - **Navegación contextual:** botón **Ir al álbum** en *En reproducción* y enlaces clicables en el nombre del artista (en Biblioteca, Álbumes, Detalle de álbum y En reproducción) para ir directamente a los álbumes de ese artista.
  - **Clic izquierdo:** acción directa (entrar al álbum/playlist o reproducir la pista).
  - **Clic derecho:** menú contextual con *Ver pistas*, *Reproducir*, *Reproducir siguiente*, *Agregar a la cola*, *Descargar offline* y *Quitar copia local*.
  - **Drag & Drop por puntero:** arrastra álbumes, pistas o playlists hacia *Siguiente en cola* (sin selección de texto).
  - **Reordenar y limpiar la cola:** handle de arrastre, botones `↑`/`↓`, `×` para quitar y botón *Limpiar* sincronizados con el pre-buffer en RAM de `libmpv`.
- **Integración nativa con Linux:**
  - **Bandeja del sistema (*System Tray*):** icono nativo con menú de control (*Mostrar/Ocultar*, *Reproducir/Pausar*, *Siguiente*, *Anterior*, *Salir*) y opción configurable en *Ajustes* para mantener la app en la bandeja al cerrar la ventana.
  - **MPRIS2 vía D-Bus** (`org.mpris.MediaPlayer2.limusc`) y teclas multimedia de hardware (`MediaPlayPause`, `MediaTrackNext`, `MediaTrackPrevious`, `MediaStop`), con soporte para `Raise`, `Quit`, `Position` y `playerctl`.
  - Caché ligero en disco únicamente para miniaturas de carátulas servidas con `convertFileSrc` y micro-portadas pixeladas de `16×16` como *placeholder* instantáneo.
- **Visualizaciones, temas y Mini-Player:**
  - **Visualización en «En reproducción»** (configurable en *Ajustes*): **Portada**, **Disco giratorio** (con grabado de metadatos si no hay carátula) o **Cassette** (con franja y detalles teñidos con la paleta de la portada y bobinado dinámico según el progreso).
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
| `hjkl` / `↑↓←→` | Mover selección arriba, abajo, izquierda y derecha (listas, cuadrículas y ajustes) |
| `gg` / `Home` | Ir al primer elemento |
| `G` / `End` | Ir al último elemento |
| `Enter` | Abrir selección o reproducir pista |
| `m` | Abrir menú de acciones para el elemento seleccionado |
| `d` | Descargar o eliminar copia local del elemento seleccionado |
| `0` / `g n` | Ir a *En reproducción* |
| `1` / `g l` | Ir a *Biblioteca* |
| `2` / `g a` | Ir a *Álbumes* |
| `3` / `g r` | Ir a *Artistas* |
| `4` / `g p` | Ir a *Playlists* |
| `5` / `g d` | Ir a *Descargas locales* |
| `Ctrl+,` / `g s` | Abrir / cerrar *Ajustes* |
| `q` | Mostrar / ocultar cola de reproducción |
| `o` | Alternar modo *Solo sin conexión* |
| `Ctrl+K` / `/` | Abrir búsqueda / paleta de comandos |
| `Ctrl+M` | Alternar modo Mini-Player |
| `?` | Abrir / cerrar guía de atajos de teclado |
| `Space` | Pausar / reanudar reproducción |
| `n` / `p` | Pista siguiente / anterior |
| `Esc` / `Backspace` | Cerrar paleta/menú/guía o volver atrás desde el detalle o *Ajustes* |

## Arquitectura

```text
├── src-tauri/src/
│   ├── plex_api/          # OAuth PIN, descubrimiento, biblioteca y /:timeline
│   ├── jellyfin_api/      # Autenticación (contraseña/Quick Connect), biblioteca y reporte de reproducción
│   ├── providers.rs       # MediaHub unificado para Plex + Jellyfin simultáneos
│   ├── audio_engine/      # libmpv2 (gapless + PipeWire) y stub (--no-default-features)
│   ├── download_manager/  # Descargas asíncronas, caché de carátulas y micro-portadas 16×16
│   ├── db/                # Esquema SQLite y repositorio local (~/.local/share/limusc)
│   ├── mpris/             # Servidor D-Bus MPRIS2 (org.mpris.MediaPlayer2.limusc)
│   ├── tray.rs            # Icono y menú de bandeja del sistema (System Tray)
│   ├── commands/          # Comandos IPC #[tauri::command]
│   ├── error.rs           # Errores tipados serializables
│   ├── models.rs          # Tipos compartidos Rust ↔ TypeScript
│   └── lib.rs / main.rs   # Arranque de Tauri v2
└── src/
    ├── app.css            # Tokens Limusc (Dark/Light) y estilos Tailwind v4
    ├── App.svelte         # Orquestación de vistas, eventos, atajos e IPC
    └── lib/
        ├── api/           # Invocación de comandos y suscripción a eventos Tauri
        ├── i18n/          # Localización Español / English
        ├── stores/        # Estado reactivo Svelte 5 (incl. drag y theme)
        ├── types/         # Interfaces TypeScript espejo de models.rs
        ├── utils/         # Extracción HSL saturada, coverImg y formateo técnico
        └── components/    # TopBar, Sidebar, Logo, LibraryOverview, LibraryGrid, AlbumDetail, SpinningDisc, CassetteDeck, QueuePanel, ActionMenu, DragGhost, PlayerBar, MiniPlayer, CommandPalette, ShortcutsModal, AuthScreen, SettingsView
```

## Instalación

### Repositorio firmado con GPG (`angelgnz // pkg`)

Limusc está disponible con actualizaciones automáticas desde **[angelgnz.github.io/packages/#limusc](https://angelgnz.github.io/packages/#limusc)** para Ubuntu/Debian (`apt`), Fedora (`dnf` / `rpm-ostree`), openSUSE (`zypper`) y Arch Linux (`pacman`):

- **Ubuntu / Debian / Mint / Pop!_OS:**
  ```bash
  curl -fsSL https://angelgnz.github.io/packages/gpg.key | sudo gpg --dearmor -o /usr/share/keyrings/angelgnz-packages.gpg
  echo "deb [arch=amd64 signed-by=/usr/share/keyrings/angelgnz-packages.gpg] https://angelgnz.github.io/packages/apt stable main" | sudo tee /etc/apt/sources.list.d/angelgnz-packages.list
  sudo apt update && sudo apt install limusc
  ```
- **Fedora (`dnf` / `rpm-ostree`):**
  ```bash
  sudo curl -fsSL https://angelgnz.github.io/packages/rpm/angelgnz-packages.repo -o /etc/yum.repos.d/angelgnz-packages.repo
  sudo dnf install limusc
  ```
- **openSUSE (`zypper`):**
  ```bash
  sudo rpm --import https://angelgnz.github.io/packages/gpg.key
  sudo zypper ar -f https://angelgnz.github.io/packages/rpm angelgnz-packages
  sudo zypper refresh && sudo zypper in limusc
  ```
- **Arch Linux / EndeavourOS / CachyOS (`pacman`):**
  ```bash
  curl -fsSL https://angelgnz.github.io/packages/gpg.key | sudo pacman-key --add -
  sudo pacman-key --lsign-key 4663D045FAB8BFB786EFCDE1246A5814FD9D8BB8
  grep -qxF '[angelgnz]' /etc/pacman.conf || printf '\n[angelgnz]\nSigLevel = Required DatabaseOptional\nServer = https://angelgnz.github.io/packages/arch/$arch\n' | sudo tee -a /etc/pacman.conf
  sudo pacman -Syu limusc
  ```

También puedes descargar los paquetes individuales (`.deb`, `.rpm`, `.pkg.tar.zst`, `.tar.gz` portable y `SHA256SUMS.txt`) desde [GitHub Releases](https://github.com/angelgnz/Limusc/releases).

## Requisitos del sistema (Linux)

### Arch / CachyOS
```bash
sudo pacman -S mpv webkit2gtk-4.1 gtk3 libayatana-appindicator pkgconf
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
