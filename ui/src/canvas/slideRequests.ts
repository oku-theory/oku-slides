// A slide asked of a deck tab (a data canvas's slide node, through `show-slide`): it waits here
// until that tab's App takes it with `goToSlide`, since the App may not be mounted yet or not have
// read its snapshot. A newer request replaces one not yet taken; the workspace drops the requests
// of closed tabs.

/** The slide last requested per deck tab, until taken. */
const requested = new Map<string, string>();
/** The mounted Apps' takers, per deck tab. */
const takers = new Map<string, Set<() => void>>();

/** Asks deck tab `tab` to show slide `slide`; a newer request replaces one not yet taken. */
export function requestSlide(tab: string, slide: string): void {
  requested.set(tab, slide);
  for (const offer of [...(takers.get(tab) ?? [])]) offer();
}

/**
 * Offers deck tab `tab`'s requested slide to `take` now and at each request, until the returned
 * function stops it. `take` returns whether it took it (an App without its snapshot leaves it);
 * a slide the deck lacks is taken all the same, and ignored.
 */
export function onSlideRequest(tab: string, take: (slide: string) => boolean): () => void {
  const offer = () => {
    const slide = requested.get(tab);
    if (slide !== undefined && take(slide)) requested.delete(tab);
  };
  let set = takers.get(tab);
  if (!set) takers.set(tab, (set = new Set()));
  set.add(offer);
  offer();
  return () => {
    set.delete(offer);
    if (set.size === 0) takers.delete(tab);
  };
}

/** Drops the request of every tab not in `live`. */
export function pruneSlideRequests(live: ReadonlySet<string>): void {
  for (const tab of requested.keys()) if (!live.has(tab)) requested.delete(tab);
}
