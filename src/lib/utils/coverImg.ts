import type { Attachment } from 'svelte/attachments';

export interface CoverImgParams {
  key: string;
  src: string | null;
  paused?: boolean;
  hasThumb?: boolean;
  hasPlaceholder?: boolean;
}

/**
 * Svelte 5 attachment for cover images supporting recycled <img> slots,
 * velocity-gated pausing during fast scroll, and 0ms display for cached covers.
 */
export function coverImg(params: CoverImgParams): Attachment<HTMLImageElement> {
  return (node: HTMLImageElement) => {
    const { key, src, paused = false, hasThumb = true, hasPlaceholder = false } = params;

    // Case 1: same album already loaded on this recycled slot
    if (node.dataset.loadedKey === key && src && node.dataset.assignedSrc === src) {
      node.classList.add('is-loaded');
      node.parentElement?.classList.remove('limusc-skeleton');
      return;
    }

    // Case 2: paused during fast scroll — hide previous pixels, stop shimmer, skip src assignment
    if (paused) {
      node.classList.remove('is-loaded', 'is-animated');
      node.parentElement?.classList.remove('limusc-skeleton');
      return;
    }

    // Case 3: not paused, waiting for URL (no src yet)
    if (!src) {
      node.classList.remove('is-loaded', 'is-animated');
      delete node.dataset.loadedKey;
      delete node.dataset.assignedSrc;
      if (hasThumb && !hasPlaceholder) {
        node.parentElement?.classList.add('limusc-skeleton');
      } else {
        node.parentElement?.classList.remove('limusc-skeleton');
      }
      return;
    }

    // Case 4: not paused, src available
    if (node.dataset.assignedSrc !== src) {
      node.classList.remove('is-loaded', 'is-animated');
      delete node.dataset.loadedKey;
      node.dataset.assignedSrc = src;
      node.src = src;
    }

    if (node.complete && node.naturalWidth > 0) {
      node.dataset.loadedKey = key;
      node.classList.remove('is-animated');
      node.classList.add('is-loaded');
      node.parentElement?.classList.remove('limusc-skeleton');
      return;
    }

    if (!hasPlaceholder) {
      node.parentElement?.classList.add('limusc-skeleton');
    } else {
      node.parentElement?.classList.remove('limusc-skeleton');
    }

    const onLoad = () => {
      if (node.dataset.assignedSrc !== src) return;
      node.dataset.loadedKey = key;
      node.classList.add('is-animated', 'is-loaded');
      node.parentElement?.classList.remove('limusc-skeleton');
    };

    const onError = () => {
      if (node.dataset.assignedSrc !== src) return;
      node.parentElement?.classList.remove('limusc-skeleton');
    };

    node.addEventListener('load', onLoad);
    node.addEventListener('error', onError);

    return () => {
      node.removeEventListener('load', onLoad);
      node.removeEventListener('error', onError);
    };
  };
}
