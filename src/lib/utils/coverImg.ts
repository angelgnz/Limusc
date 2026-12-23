/**
 * Svelte action that marks a cover image loaded and removes the skeleton shimmer
 * from its parent container (including when the image is already browser-cached).
 */
export function coverImg(node: HTMLImageElement) {
  const markLoaded = () => {
    node.classList.add('is-loaded');
    node.parentElement?.classList.remove('limusc-skeleton');
  };

  const markError = () => {
    node.parentElement?.classList.remove('limusc-skeleton');
  };

  if (node.complete && node.naturalWidth > 0) {
    markLoaded();
  }

  node.addEventListener('load', markLoaded);
  node.addEventListener('error', markError);

  return {
    destroy() {
      node.removeEventListener('load', markLoaded);
      node.removeEventListener('error', markError);
    },
  };
}
