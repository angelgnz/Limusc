<script lang="ts">
  import { extractPaletteFromImageUrl } from '../utils/colorExtract';

  interface Props {
    coverUrl: string | null;
    title: string;
    artist: string;
    album: string;
    specsLabel: string;
    trackIndex?: number | null;
    discIndex?: number | null;
    progressPercent?: number;
    paused?: boolean;
    width?: number;
  }

  let {
    coverUrl,
    title,
    artist,
    album,
    specsLabel,
    trackIndex = null,
    discIndex = null,
    progressPercent = 0,
    paused = false,
    width = 420,
  }: Props = $props();

  const uid = $props.id();

  let color1 = $state('#FFB340');
  let color2 = $state('#F25F5C');
  let color3 = $state('#8B5CF6');

  $effect(() => {
    const url = coverUrl;
    if (!url) {
      color1 = '#FFB340';
      color2 = '#F25F5C';
      color3 = '#8B5CF6';
      return;
    }
    let cancelled = false;
    void extractPaletteFromImageUrl(url, 'dark').then((pal) => {
      if (cancelled) return;
      color1 = pal.tone1;
      color2 = pal.tone2;
      color3 = pal.tone3;
    });
    return () => {
      cancelled = true;
    };
  });

  function truncateLabel(value: string, maxChars: number): string {
    const trimmed = value.trim();
    const chars = [...trimmed];
    if (chars.length <= maxChars) return trimmed;
    return `${chars.slice(0, Math.max(1, maxChars - 1)).join('').trimEnd()}…`;
  }

  let titleLabel = $derived(truncateLabel(title || 'LIMUSC', 22));
  let artistLabel = $derived(truncateLabel(artist, 22));
  let albumLabel = $derived(truncateLabel(album, 24));
  let specsText = $derived(truncateLabel(specsLabel, 24));

  let sideLabel = $derived.by(() => {
    const sideLetter = discIndex && discIndex > 1 ? String.fromCharCode(64 + Math.min(26, discIndex)) : 'A';
    if (trackIndex && trackIndex > 0) {
      return `SIDE ${sideLetter} · ${String(trackIndex).padStart(2, '0')}`;
    }
    return `SIDE ${sideLetter} · GAPLESS`;
  });

  let clampedProgress = $derived(Math.max(0, Math.min(100, progressPercent)) / 100);
  // Tape winds from right supply reel into left take-up reel as playback progresses
  let leftTapeRadius = $derived(Number((24 + clampedProgress * 13).toFixed(1)));
  let rightTapeRadius = $derived(Number((37 - clampedProgress * 13).toFixed(1)));
  let height = $derived(Math.round((width * 268) / 420));
</script>

<svg
  xmlns="http://www.w3.org/2000/svg"
  viewBox="0 0 420 268"
  {width}
  {height}
  role="img"
  aria-label="{title} — {artist}"
  class={['limusc-cassette', 'select-none', paused && 'paused']}
>
  <defs>
    <linearGradient id="{uid}-body" x1="6" y1="6" x2="6" y2="262" gradientUnits="userSpaceOnUse">
      <stop offset="0" stop-color="#262934" />
      <stop offset="1" stop-color="#14161D" />
    </linearGradient>

    <linearGradient id="{uid}-stripe" x1="34" y1="60" x2="386" y2="60" gradientUnits="userSpaceOnUse">
      <stop offset="0" stop-color={color1} />
      <stop offset="0.55" stop-color={color2} />
      <stop offset="1" stop-color={color3} />
    </linearGradient>

    <linearGradient id="{uid}-label-tint" x1="34" y1="28" x2="386" y2="176" gradientUnits="userSpaceOnUse">
      <stop offset="0" stop-color={color1} stop-opacity="0.11" />
      <stop offset="0.55" stop-color={color2} stop-opacity="0.06" />
      <stop offset="1" stop-color={color3} stop-opacity="0.11" />
    </linearGradient>

    <linearGradient id="{uid}-window" x1="64" y1="84" x2="64" y2="156" gradientUnits="userSpaceOnUse">
      <stop offset="0" stop-color="#0A0B0F" />
      <stop offset="1" stop-color="#12141B" />
    </linearGradient>

    <clipPath id="{uid}-win-clip">
      <path d="M76 85 L344 85 C350.075 85 355 89.925 355 96 L355 144 C355 150.075 350.075 155 344 155 L76 155 C69.925 155 65 150.075 65 144 L65 96 C65 89.925 69.925 85 76 85 Z" />
    </clipPath>
  </defs>

  <!-- Outer shell -->
  <path
    d="M24 6 L396 6 C405.941 6 414 14.059 414 24 L414 244 C414 253.941 405.941 262 396 262 L24 262 C14.059 262 6 253.941 6 244 L6 24 C6 14.059 14.059 6 24 6 Z"
    fill="url(#{uid}-body)"
    stroke="#353A4A"
    stroke-width="2"
  />
  <!-- Subtle cover-colored shell highlight -->
  <path
    d="M24 6 L396 6 C405.941 6 414 14.059 414 24 L414 244 C414 253.941 405.941 262 396 262 L24 262 C14.059 262 6 253.941 6 244 L6 24 C6 14.059 14.059 6 24 6 Z"
    fill="none"
    stroke={color1}
    stroke-opacity="0.22"
    stroke-width="1"
  />

  <!-- Corner screws -->
  <g>
    <circle cx="24" cy="24" r="6" fill="#0E1016" stroke="#3F4558" stroke-width="1.5" />
    <circle cx="396" cy="24" r="6" fill="#0E1016" stroke="#3F4558" stroke-width="1.5" />
    <circle cx="24" cy="244" r="6" fill="#0E1016" stroke="#3F4558" stroke-width="1.5" />
    <circle cx="396" cy="244" r="6" fill="#0E1016" stroke="#3F4558" stroke-width="1.5" />
  </g>
  <g>
    <line x1="21" y1="21" x2="27" y2="27" stroke="#3F4558" stroke-width="1.2" />
    <line x1="393" y1="27" x2="399" y2="21" stroke="#3F4558" stroke-width="1.2" />
    <line x1="21" y1="247" x2="27" y2="241" stroke="#3F4558" stroke-width="1.2" />
    <line x1="393" y1="241" x2="399" y2="247" stroke="#3F4558" stroke-width="1.2" />
  </g>

  <!-- Label card tinted by cover palette -->
  <path
    d="M44 28 L376 28 C381.523 28 386 32.477 386 38 L386 166 C386 171.523 381.523 176 376 176 L44 176 C38.477 176 34 171.523 34 166 L34 38 C34 32.477 38.477 28 44 28 Z"
    fill="#1C1F29"
    stroke="#2F3444"
    stroke-width="1.5"
  />
  <path
    d="M44 28 L376 28 C381.523 28 386 32.477 386 38 L386 166 C386 171.523 381.523 176 376 176 L44 176 C38.477 176 34 171.523 34 166 L34 38 C34 32.477 38.477 28 44 28 Z"
    fill="url(#{uid}-label-tint)"
  />

  <!-- Cover palette accent stripe -->
  <rect x="34" y="60" width="352" height="6" fill="url(#{uid}-stripe)" />

  <!-- Top label row: track title + side/track -->
  <text
    x="48"
    y="50"
    fill="#F2F4F8"
    font-family="var(--font-display, system-ui, sans-serif)"
    font-size="13.5"
    font-weight="700"
  >
    {titleLabel}
  </text>
  <text
    x="372"
    y="50"
    fill="#9CA3B5"
    font-family="var(--font-mono, ui-monospace, SFMono-Regular, Menlo, monospace)"
    font-size="10.5"
    text-anchor="end"
  >
    {sideLabel}
  </text>

  <!-- Sub-label row under stripe: artist + album -->
  <text
    x="48"
    y="78"
    fill="#CBD5E1"
    font-family="var(--font-mono, ui-monospace, SFMono-Regular, Menlo, monospace)"
    font-size="9.5"
  >
    {artistLabel}
  </text>
  <text
    x="372"
    y="78"
    fill="#8E95A8"
    font-family="var(--font-mono, ui-monospace, SFMono-Regular, Menlo, monospace)"
    font-size="9.5"
    text-anchor="end"
  >
    {albumLabel}
  </text>

  <!-- Bottom label strip: real audio specs -->
  <line x1="50" y1="166" x2="128" y2="166" stroke={color1} stroke-opacity="0.3" stroke-width="1.5" />
  <text
    x="210"
    y="170"
    fill="#9AA2B5"
    font-family="var(--font-mono, ui-monospace, SFMono-Regular, Menlo, monospace)"
    font-size="9.5"
    text-anchor="middle"
  >
    {specsText}
  </text>
  <line x1="292" y1="166" x2="370" y2="166" stroke={color3} stroke-opacity="0.3" stroke-width="1.5" />

  <!-- Tape window background -->
  <path
    d="M76 84 L344 84 C350.627 84 356 89.373 356 96 L356 144 C356 150.627 350.627 156 344 156 L76 156 C69.373 156 64 150.627 64 144 L64 96 C64 89.373 69.373 84 76 84 Z"
    fill="url(#{uid}-window)"
  />

  <g clip-path="url(#{uid}-win-clip)">
    <!-- Wound tape spools reflecting playback progress -->
    <circle cx="130" cy="120" r={leftTapeRadius} fill="#1F1916" stroke="#3B312B" stroke-width="1.5" />
    <circle cx="290" cy="120" r={rightTapeRadius} fill="#1F1916" stroke="#3B312B" stroke-width="1.5" />

    <!-- Left reel -->
    <g class="reel-left">
      <circle cx="130" cy="120" r="21" fill="#E6E9F0" />
      <circle cx="130" cy="120" r="13" fill="#0B0D12" />
      <g>
        <path d="M128 105 L132 105 C132.552 105 133 105.448 133 106 L133 111 C133 111.552 132.552 112 132 112 L128 112 C127.448 112 127 111.552 127 111 L127 106 C127 105.448 127.448 105 128 105 Z" fill="#E6E9F0" />
        <path d="M128 128 L132 128 C132.552 128 133 128.448 133 129 L133 134 C133 134.552 132.552 135 132 135 L128 135 C127.448 135 127 134.552 127 134 L127 129 C127 128.448 127.448 128 128 128 Z" fill="#E6E9F0" />
        <path d="M141.99 110.768 L143.99 114.232 C144.267 114.71 144.103 115.322 143.624 115.598 L139.294 118.098 C138.816 118.374 138.204 118.21 137.928 117.732 L135.928 114.268 C135.652 113.79 135.816 113.178 136.294 112.902 L140.624 110.402 C141.103 110.126 141.714 110.29 141.99 110.768 Z" fill="#E6E9F0" />
        <path d="M143.99 125.768 L141.99 129.232 C141.714 129.71 141.103 129.874 140.624 129.598 L136.294 127.098 C135.816 126.822 135.652 126.21 135.928 125.732 L137.928 122.268 C138.204 121.79 138.816 121.626 139.294 121.902 L143.624 124.402 C144.103 124.678 144.267 125.29 143.99 125.768 Z" fill="#E6E9F0" />
        <path d="M118.01 129.232 L116.01 125.768 C115.733 125.29 115.897 124.678 116.376 124.402 L120.706 121.902 C121.184 121.626 121.796 121.79 122.072 122.268 L124.072 125.732 C124.348 126.21 124.184 126.822 123.706 127.098 L119.376 129.598 C118.897 129.874 118.286 129.71 118.01 129.232 Z" fill="#E6E9F0" />
        <path d="M116.01 114.232 L118.01 110.768 C118.286 110.29 118.897 110.126 119.376 110.402 L123.706 112.902 C124.184 113.178 124.348 113.79 124.072 114.268 L122.072 117.732 C121.796 118.21 121.184 118.374 120.706 118.098 L116.376 115.598 C115.897 115.322 115.733 114.71 116.01 114.232 Z" fill="#E6E9F0" />
      </g>
      <circle cx="130" cy="103" r="2" fill={color1} />
    </g>

    <!-- Right reel -->
    <g class="reel-right">
      <circle cx="290" cy="120" r="21" fill="#E6E9F0" />
      <circle cx="290" cy="120" r="13" fill="#0B0D12" />
      <g>
        <path d="M288 105 L292 105 C292.552 105 293 105.448 293 106 L293 111 C293 111.552 292.552 112 292 112 L288 112 C287.448 112 287 111.552 287 111 L287 106 C287 105.448 287.448 105 288 105 Z" fill="#E6E9F0" />
        <path d="M288 128 L292 128 C292.552 128 293 128.448 293 129 L293 134 C293 134.552 292.552 135 292 135 L288 135 C287.448 135 287 134.552 287 134 L287 129 C287 128.448 287.448 128 288 128 Z" fill="#E6E9F0" />
        <path d="M301.99 110.768 L303.99 114.232 C304.267 114.71 304.103 115.322 303.624 115.598 L299.294 118.098 C298.816 118.374 298.204 118.21 297.928 117.732 L295.928 114.268 C295.652 113.79 295.816 113.178 296.294 112.902 L300.624 110.402 C301.103 110.126 301.714 110.29 301.99 110.768 Z" fill="#E6E9F0" />
        <path d="M303.99 125.768 L301.99 129.232 C301.714 129.71 301.103 129.874 300.624 129.598 L296.294 127.098 C295.816 126.822 295.652 126.21 295.928 125.732 L297.928 122.268 C298.204 121.79 298.816 121.626 299.294 121.902 L303.624 124.402 C304.103 124.678 304.267 125.29 303.99 125.768 Z" fill="#E6E9F0" />
        <path d="M278.01 129.232 L276.01 125.768 C275.733 125.29 275.897 124.678 276.376 124.402 L280.706 121.902 C281.184 121.626 281.796 121.79 282.072 122.268 L284.072 125.732 C284.348 126.21 284.184 126.822 283.706 127.098 L279.376 129.598 C278.897 129.874 278.286 129.71 278.01 129.232 Z" fill="#E6E9F0" />
        <path d="M276.01 114.232 L278.01 110.768 C278.286 110.29 278.897 110.126 279.376 110.402 L283.706 112.902 C284.184 113.178 284.348 113.79 284.072 114.268 L282.072 117.732 C281.796 118.21 281.184 118.374 280.706 118.098 L276.376 115.598 C275.897 115.322 275.733 114.71 276.01 114.232 Z" fill="#E6E9F0" />
      </g>
      <circle cx="290" cy="103" r="2" fill={color3} />
    </g>

    <!-- Center window gauge -->
    <path
      d="M183 96 L237 96 C239.761 96 242 98.239 242 101 L242 135 C242 137.761 239.761 140 237 140 L183 140 C180.239 140 178 137.761 178 135 L178 101 C178 98.239 180.239 96 183 96 Z"
      fill="#161922"
      stroke="#2D3242"
      stroke-width="1.2"
    />
    <line x1="194" y1="96" x2="194" y2="106" stroke="#454C61" stroke-width="1.5" />
    <line x1="210" y1="96" x2="210" y2="110" stroke={color1} stroke-width="1.5" />
    <line x1="226" y1="96" x2="226" y2="106" stroke="#454C61" stroke-width="1.5" />

    <!-- Subtle window glass highlight -->
    <rect x="64" y="84" width="292" height="22" fill="#FFFFFF" opacity="0.035" />
  </g>

  <!-- Window frame -->
  <path
    d="M76 84 L344 84 C350.627 84 356 89.373 356 96 L356 144 C356 150.627 350.627 156 344 156 L76 156 C69.373 156 64 150.627 64 144 L64 96 C64 89.373 69.373 84 76 84 Z"
    fill="none"
    stroke="#353A4A"
    stroke-width="1.5"
  />

  <!-- Bottom trapezoid capstan bridge -->
  <path
    d="M86 262 L106 206 C108.667 199.333 114 196 122 196 L298 196 C306 196 311.333 199.333 314 206 L334 262 Z"
    fill="#1C1F28"
    stroke="#303545"
    stroke-width="1.5"
  />

  <!-- Capstan holes -->
  <g>
    <circle cx="142" cy="236" r="9" fill="#0A0B0F" stroke="#353A4A" stroke-width="1.5" />
    <circle cx="278" cy="236" r="9" fill="#0A0B0F" stroke="#353A4A" stroke-width="1.5" />
    <path
      d="M177 232 L183 232 C184.657 232 186 233.343 186 235 L186 241 C186 242.657 184.657 244 183 244 L177 244 C175.343 244 174 242.657 174 241 L174 235 C174 233.343 175.343 232 177 232 Z"
      fill="#0A0B0F"
      stroke="#353A4A"
      stroke-width="1.5"
    />
    <path
      d="M237 232 L243 232 C244.657 232 246 233.343 246 235 L246 241 C246 242.657 244.657 244 243 244 L237 244 C235.343 244 234 242.657 234 241 L234 235 C234 233.343 235.343 232 237 232 Z"
      fill="#0A0B0F"
      stroke="#353A4A"
      stroke-width="1.5"
    />
  </g>
</svg>

<style>
  .limusc-cassette {
    display: block;
    max-width: 100%;
    height: auto;
  }

  .reel-left {
    transform-origin: 130px 120px;
    will-change: transform;
    animation: cassette-spin 3.2s linear infinite;
  }

  .reel-right {
    transform-origin: 290px 120px;
    will-change: transform;
    animation: cassette-spin 3.2s linear infinite;
  }

  .limusc-cassette.paused .reel-left,
  .limusc-cassette.paused .reel-right {
    animation-play-state: paused;
  }

  @keyframes cassette-spin {
    from {
      transform: rotate(0deg);
    }
    to {
      transform: rotate(360deg);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .reel-left,
    .reel-right {
      animation: none;
    }
  }
</style>
