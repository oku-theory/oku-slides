// React Flow in happy-dom: it draws an edge only once both nodes are measured, through a
// ResizeObserver and their offset sizes, which happy-dom never reports. `measureFlow` fakes both
// until the returned function restores them.

export function measureFlow(): () => void {
  const realObserver = globalThis.ResizeObserver;
  globalThis.ResizeObserver = class {
    constructor(private readonly report: ResizeObserverCallback) {}
    observe(target: Element) {
      queueMicrotask(() => this.report([{ target } as ResizeObserverEntry], this as unknown as ResizeObserver));
    }
    unobserve() {}
    disconnect() {}
  } as unknown as typeof ResizeObserver;
  const sizes = ["offsetWidth", "offsetHeight"].map((key) => {
    const real = Object.getOwnPropertyDescriptor(HTMLElement.prototype, key);
    Object.defineProperty(HTMLElement.prototype, key, { configurable: true, get: () => 100 });
    return [key, real] as const;
  });
  return () => {
    globalThis.ResizeObserver = realObserver;
    for (const [key, real] of sizes) if (real) Object.defineProperty(HTMLElement.prototype, key, real);
  };
}
