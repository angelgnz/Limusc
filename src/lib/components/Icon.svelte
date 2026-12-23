<script lang="ts">
  interface Props {
    name:
      | 'search'
      | 'play'
      | 'pause'
      | 'prev'
      | 'next'
      | 'shuffle'
      | 'download'
      | 'check'
      | 'trash'
      | 'refresh'
      | 'palette'
      | 'disc'
      | 'library'
      | 'users'
      | 'list-music'
      | 'hard-drive'
      | 'settings'
      | 'panel-right'
      | 'minimize'
      | 'maximize'
      | 'close'
      | 'pin'
      | 'volume'
      | 'volume-x'
      | 'wifi-off'
      | 'server'
      | 'arrow-left'
      | 'terminal'
      | 'plus'
      | 'log-out'
      | 'grip'
      | 'arrow-up'
      | 'arrow-down'
      | 'list-plus'
      | 'list-end'
      | 'alert-triangle'
      | 'keyboard';
    size?: number;
    class?: string;
  }

  let { name, size = 16, class: className = '' }: Props = $props();
</script>

<svg
  xmlns="http://www.w3.org/2000/svg"
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill="none"
  stroke="currentColor"
  stroke-width="1.65"
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
  class={className}
>
  {#if name === 'search'}
    <circle cx="11" cy="11" r="7" /><path d="m20 20-3.5-3.5" />
  {:else if name === 'play'}
    <polygon points="7 5 19 12 7 19 7 5" fill="currentColor" stroke="none" />
  {:else if name === 'pause'}
    <rect x="6" y="5" width="4" height="14" rx="1" fill="currentColor" stroke="none" />
    <rect x="14" y="5" width="4" height="14" rx="1" fill="currentColor" stroke="none" />
  {:else if name === 'prev'}
    <path d="M6 6v12" /><polygon points="18 6 9 12 18 18 18 6" fill="currentColor" stroke="none" />
  {:else if name === 'next'}
    <path d="M18 6v12" /><polygon points="6 6 15 12 6 18 6 6" fill="currentColor" stroke="none" />
  {:else if name === 'shuffle'}
    <path d="M16 3h5v5" /><path d="M4 20 21 3" /><path d="M21 16v5h-5" /><path d="M15 15l6 6" /><path d="M4 4l5 5" />
  {:else if name === 'download'}
    <path d="M12 4v11" /><path d="m7 10 5 5 5-5" /><path d="M5 19h14" />
  {:else if name === 'check'}
    <path d="m5 12 5 5 9-9" />
  {:else if name === 'trash'}
    <path d="M4 7h16" /><path d="M9 7V4h6v3" /><path d="M6 7l1 13h10l1-13" />
  {:else if name === 'refresh'}
    <path d="M21 12a9 9 0 1 1-2.64-6.36" /><path d="M21 3v6h-6" />
  {:else if name === 'palette'}
    <circle cx="13.5" cy="6.5" r=".75" fill="currentColor" /><circle cx="17.5" cy="10.5" r=".75" fill="currentColor" /><circle cx="8.5" cy="7.5" r=".75" fill="currentColor" /><circle cx="6.5" cy="12.5" r=".75" fill="currentColor" />
    <path d="M12 2C6.5 2 2 6.5 2 12s4.5 10 10 10c.93 0 1.5-.67 1.5-1.5 0-.39-.15-.74-.39-1.01-.23-.26-.38-.61-.38-1 0-.83.67-1.5 1.5-1.5H16c3.31 0 6-2.69 6-6 0-4.96-4.49-9-10-9z" />
  {:else if name === 'disc'}
    <circle cx="12" cy="12" r="9" /><circle cx="12" cy="12" r="2.5" />
  {:else if name === 'library'}
    <path d="M4 4h4v16H4z" /><path d="M10 4h4v16h-4z" /><path d="m16 5 4 14" />
  {:else if name === 'users'}
    <circle cx="9" cy="8" r="3.5" /><path d="M3 19c0-3 2.5-5 6-5s6 2 6 5" /><path d="M16 11a3 3 0 1 0-1-5.8" /><path d="M21 19c0-2.2-1.5-3.9-4-4.6" />
  {:else if name === 'list-music'}
    <path d="M4 6h12" /><path d="M4 12h10" /><path d="M4 18h8" /><path d="M18 17V7l3-1" /><circle cx="16" cy="17" r="2" />
  {:else if name === 'hard-drive'}
    <rect x="3" y="13" width="18" height="7" rx="1.5" /><path d="M6 16.5h.01" /><path d="M10 16.5h.01" /><path d="m5 13 2-8h10l2 8" />
  {:else if name === 'settings'}
    <path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z" />
    <circle cx="12" cy="12" r="3" />
  {:else if name === 'panel-right'}
    <rect x="3" y="4" width="18" height="16" rx="1.5" /><path d="M15 4v16" />
  {:else if name === 'minimize'}
    <path d="M5 12h14" />
  {:else if name === 'maximize'}
    <rect x="5" y="5" width="14" height="14" rx="1" />
  {:else if name === 'close'}
    <path d="M6 6l12 12M18 6 6 18" />
  {:else if name === 'pin'}
    <path d="M12 17v5" /><path d="M5 17h14v-1.8a2 2 0 0 0-1.1-1.8L16 12.5V6l1-2H7l1 2v6.5l-1.9.9A2 2 0 0 0 5 15.2Z" />
  {:else if name === 'volume'}
    <path d="M11 5 6 9H3v6h3l5 4V5z" /><path d="M15.5 8.5a5 5 0 0 1 0 7" /><path d="M18.5 5.5a9 9 0 0 1 0 13" />
  {:else if name === 'volume-x'}
    <path d="M11 5 6 9H3v6h3l5 4V5z" /><path d="m22 9-6 6M16 9l6 6" />
  {:else if name === 'wifi-off'}
    <path d="M2 2l20 20" /><path d="M8.5 16.5a5 5 0 0 1 7 0" /><path d="M5 12.55a11 11 0 0 1 5.17-2.69" /><path d="M19 12.55a11 11 0 0 0-2.06-1.44" /><circle cx="12" cy="20" r=".8" fill="currentColor" />
  {:else if name === 'server'}
    <rect x="3" y="4" width="18" height="7" rx="1.5" /><rect x="3" y="13" width="18" height="7" rx="1.5" /><path d="M7 7.5h.01M7 16.5h.01" />
  {:else if name === 'arrow-left'}
    <path d="m12 5-7 7 7 7" /><path d="M5 12h14" />
  {:else if name === 'terminal'}
    <path d="m5 7 5 5-5 5" /><path d="M12 17h7" />
  {:else if name === 'plus'}
    <path d="M12 5v14M5 12h14" />
  {:else if name === 'log-out'}
    <path d="M9 4H5v16h4" /><path d="m16 8 4 4-4 4" /><path d="M9 12h11" />
  {:else if name === 'grip'}
    <circle cx="9" cy="6" r="1.1" fill="currentColor" stroke="none" /><circle cx="15" cy="6" r="1.1" fill="currentColor" stroke="none" />
    <circle cx="9" cy="12" r="1.1" fill="currentColor" stroke="none" /><circle cx="15" cy="12" r="1.1" fill="currentColor" stroke="none" />
    <circle cx="9" cy="18" r="1.1" fill="currentColor" stroke="none" /><circle cx="15" cy="18" r="1.1" fill="currentColor" stroke="none" />
  {:else if name === 'arrow-up'}
    <path d="M12 19V5" /><path d="m6 11 6-6 6 6" />
  {:else if name === 'arrow-down'}
    <path d="M12 5v14" /><path d="m6 13 6 6 6-6" />
  {:else if name === 'list-plus'}
    <path d="M4 6h12" /><path d="M4 12h8" /><path d="M4 18h8" /><path d="M18 11v6" /><path d="M15 14h6" />
  {:else if name === 'list-end'}
    <path d="M4 6h16" /><path d="M4 12h10" /><path d="M4 18h7" /><path d="m16 15 3 3-3 3" /><path d="M19 18h-5" />
  {:else if name === 'alert-triangle'}
    <path d="m12 3 9 17H3L12 3z" /><path d="M12 9v5" /><path d="M12 17h.01" />
  {:else if name === 'keyboard'}
    <rect x="2" y="5" width="20" height="14" rx="2" /><path d="M6 9h.01M10 9h.01M14 9h.01M18 9h.01M8 13h.01M12 13h.01M16 13h.01M7 16h10" />
  {/if}
</svg>
