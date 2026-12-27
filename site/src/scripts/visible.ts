/** Calls back when the element enters or leaves the screen, or the tab is hidden. */
export function whenVisible(el: Element, cb: (visible: boolean) => void) {
  let visible = false;
  const update = () => cb(visible && document.visibilityState === 'visible');
  new IntersectionObserver(([e]) => {
    visible = e.isIntersecting;
    update();
  }).observe(el);
  document.addEventListener('visibilitychange', update);
}
