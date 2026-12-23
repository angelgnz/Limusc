<script lang="ts">
  interface Props {
    size?: number;
    class?: string;
  }

  let { size = 16, class: className = '' }: Props = $props();
</script>

<svg
  xmlns="http://www.w3.org/2000/svg"
  viewBox="0 0 24 24"
  width={size}
  height={size}
  aria-hidden="true"
  class={className}
>
  <path
    d="M 5 4.5 L 5 18 Q 5 19.5 6.5 19.5 L 19 19.5"
    fill="none"
    stroke="currentColor"
    stroke-width="2.5"
    stroke-linecap="round"
    stroke-linejoin="round"
  />
  <path
    d="M 10 6.8 Q 10 5.6 11.1 6.2 L 17.6 9.9 Q 18.6 10.5 17.6 11.1 L 11.1 14.8 Q 10 15.4 10 14.2 Z"
    fill="currentColor"
  />
</svg>
