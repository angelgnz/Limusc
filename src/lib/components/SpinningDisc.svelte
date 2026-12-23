<script lang="ts">
  interface Props {
    coverUrl: string | null;
    artist: string;
    album: string;
    title: string;
    paused?: boolean;
    size?: number;
  }

  let { coverUrl, artist, album, title, paused = false, size = 288 }: Props = $props();

  const uid = $props.id();
  let imgFailed = $state(false);

  $effect(() => {
    void coverUrl;
    imgFailed = false;
  });

  function truncateLabel(value: string, maxChars: number): string {
    const trimmed = value.trim();
    const chars = [...trimmed];
    if (chars.length <= maxChars) return trimmed;
    return `${chars.slice(0, Math.max(1, maxChars - 1)).join('').trimEnd()}…`;
  }

  let hasCover = $derived(Boolean(coverUrl) && !imgFailed);
  let artistLabel = $derived(truncateLabel(artist, 24).toUpperCase());
  let albumLabel = $derived(truncateLabel(album, 26).toUpperCase());
  let titleLabel = $derived(truncateLabel(title, 24));
</script>

<svg
  xmlns="http://www.w3.org/2000/svg"
  viewBox="0 0 320 320"
  width={size}
  height={size}
  role="img"
  aria-label="{title} — {artist}"
  class={['limusc-disc', 'select-none', paused && 'paused', !hasCover && 'no-cover']}
>
  <defs>
    <clipPath id="{uid}-outer">
      <circle cx="160" cy="160" r="142" />
    </clipPath>

    <mask id="{uid}-hole">
      <rect x="0" y="0" width="320" height="320" fill="white" />
      <circle cx="160" cy="160" r="28" fill="black" />
    </mask>

    <linearGradient id="{uid}-sheen" x1="12%" y1="8%" x2="88%" y2="92%">
      <stop offset="0%" stop-color="#FFFFFF" stop-opacity="0.24" />
      <stop offset="36%" stop-color="#FFFFFF" stop-opacity="0.04" />
      <stop offset="62%" stop-color="var(--tone-1, #FFB340)" stop-opacity="0.07" />
      <stop offset="85%" stop-color="var(--tone-2, #8B5CF6)" stop-opacity="0.09" />
      <stop offset="100%" stop-color="#FFFFFF" stop-opacity="0.12" />
    </linearGradient>

    <radialGradient id="{uid}-fallback" cx="50%" cy="45%" r="55%">
      <stop offset="0%" stop-color="#232838" />
      <stop offset="72%" stop-color="#141720" />
      <stop offset="100%" stop-color="#0B0D12" />
    </radialGradient>

    <linearGradient id="{uid}-hub" x1="0%" y1="0%" x2="100%" y2="100%">
      <stop offset="0%" stop-color="#F8FAFC" />
      <stop offset="50%" stop-color="#94A3B8" />
      <stop offset="100%" stop-color="#334155" />
    </linearGradient>
  </defs>

  <!-- Subtle drop shadow -->
  <circle cx="160" cy="166" r="142" fill="#000000" opacity="0.38" />

  <!-- Rotating disc body -->
  <g class="cd-cover-spin" clip-path="url(#{uid}-outer)" mask="url(#{uid}-hole)">
    <g class="cover-art">
      <circle cx="160" cy="160" r="142" fill="#181B24" />
      {#if coverUrl && !imgFailed}
        <image
          href={coverUrl}
          x="18"
          y="18"
          width="284"
          height="284"
          preserveAspectRatio="xMidYMid slice"
          onerror={() => {
            imgFailed = true;
          }}
        />
      {/if}
      <circle cx="160" cy="160" r="136" fill="none" stroke="#0B0D12" stroke-opacity="0.32" stroke-width="12" />
    </g>

    <g class="fallback-label">
      <circle cx="160" cy="160" r="142" fill="url(#{uid}-fallback)" />
      <circle
        cx="160"
        cy="160"
        r="134"
        fill="none"
        stroke="var(--accent, #FFB340)"
        stroke-opacity="0.28"
        stroke-width="1.5"
        stroke-dasharray="6 6"
      />

      <text x="160" y="78" text-anchor="middle" class="meta-sub">{artistLabel}</text>
      <text x="160" y="98" text-anchor="middle" class="meta-album">{albumLabel}</text>
      <text x="160" y="232" text-anchor="middle" class="meta-title">{titleLabel}</text>
    </g>

    <!-- Grooves -->
    <g fill="none" stroke="#FFFFFF" stroke-opacity="0.1" stroke-width="1">
      <circle cx="160" cy="160" r="58" />
      <circle cx="160" cy="160" r="76" />
      <circle cx="160" cy="160" r="94" />
      <circle cx="160" cy="160" r="112" />
      <circle cx="160" cy="160" r="128" />
    </g>
  </g>

  <!-- Static optical sheen -->
  <circle cx="160" cy="160" r="142" fill="url(#{uid}-sheen)" mask="url(#{uid}-hole)" pointer-events="none" />

  <!-- Accent outer rim -->
  <circle
    cx="160"
    cy="160"
    r="141.5"
    fill="none"
    stroke="var(--accent, #EAB308)"
    stroke-opacity="0.52"
    stroke-width="1.5"
  />

  <!-- Metallic center hub and spindle hole -->
  <circle cx="160" cy="160" r="44" fill="#0D0F14" fill-opacity="0.55" stroke="url(#{uid}-hub)" stroke-width="3.5" />
  <circle cx="160" cy="160" r="28.5" fill="var(--bg, #090A0E)" stroke="var(--outline-variant, #334155)" stroke-width="1.5" />
</svg>

<style>
  .limusc-disc {
    display: block;
    overflow: visible;
  }

  .cd-cover-spin {
    transform-origin: 160px 160px;
    will-change: transform;
    animation: cd-rotate 8s linear infinite;
  }

  .limusc-disc.paused .cd-cover-spin {
    animation-play-state: paused;
  }

  .fallback-label {
    display: none;
  }

  .limusc-disc.no-cover .cover-art {
    display: none;
  }

  .limusc-disc.no-cover .fallback-label {
    display: block;
  }

  .meta-title {
    font-family: var(--font-display, system-ui, -apple-system, sans-serif);
    font-size: 14.5px;
    font-weight: 700;
    fill: #f8fafc;
  }

  .meta-sub {
    font-family: var(--font-mono, ui-monospace, SFMono-Regular, Menlo, monospace);
    font-size: 10.5px;
    fill: #cbd5e1;
  }

  .meta-album {
    font-family: var(--font-mono, ui-monospace, SFMono-Regular, Menlo, monospace);
    font-size: 9.5px;
    fill: #94a3b8;
  }

  @keyframes cd-rotate {
    from {
      transform: rotate(0deg);
    }
    to {
      transform: rotate(360deg);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .cd-cover-spin {
      animation: none;
    }
  }
</style>
