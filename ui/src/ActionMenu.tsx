// Un menu d'actions derrière un bouton burger : ce qui sert rarement se fait
// oublier. Fermé par Échap, par un clic ailleurs ou après un choix.

import { type ReactNode, useEffect, useRef, useState } from "react";
import { keyLabel } from "./keys";

/**
 * A menu action and its shortcut.
 *
 * `shortcut`: written the macOS way (`⌘⇧S`), shown in the platform's notation. `key`: a stable
 * React key (default the index). A disabled entry shows `aria-disabled`, stays focusable and
 * reachable by the arrow keys, and choosing it does nothing.
 */
export type MenuEntry = {
  key?: string;
  label: string;
  /** Tooltip, for a label the menu may cut. */
  title?: string;
  shortcut?: string;
  /** A pictogram before the label (`Icon`), decorative. */
  icon?: ReactNode;
} & ({ disabled?: false; onSelect: () => void } | { disabled: true; onSelect?: undefined });

const BURGER = (
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" aria-hidden>
    <line x1="5" y1="7" x2="19" y2="7" /><line x1="5" y1="12" x2="19" y2="12" /><line x1="5" y1="17" x2="19" y2="17" />
  </svg>
);

export interface ActionMenuProps {
  /** The button's and the menu's accessible name. */
  label: string;
  entries: MenuEntry[];
  /** Classes du bouton. */
  triggerClass: string;
  /** Extra classes of the root. */
  className?: string;
  /** The button's content; default the burger. */
  trigger?: ReactNode;
}

/** Un bouton burger et son menu. */
export function ActionMenu({ label, entries, triggerClass, className, trigger: content = BURGER }: ActionMenuProps) {
  const [open, setOpen] = useState(false);
  const root = useRef<HTMLDivElement>(null);
  const trigger = useRef<HTMLButtonElement>(null);
  const list = useRef<HTMLDivElement>(null);

  const items = () => [...(root.current?.querySelectorAll<HTMLButtonElement>('[role="menuitem"]') ?? [])];
  const close = (refocus: boolean) => {
    setOpen(false);
    if (refocus) trigger.current?.focus();
  };

  // The first entry, or the list itself when there is none.
  const focusFirst = () => (items()[0] ?? list.current)?.focus();

  useEffect(() => {
    if (!open) return;
    focusFirst();
    const away = (e: PointerEvent) => {
      if (!root.current?.contains(e.target as Node)) setOpen(false);
    };
    document.addEventListener("pointerdown", away);
    return () => document.removeEventListener("pointerdown", away);
  }, [open]);

  // Entries changed while open: when the focused one is gone, focus stays in the menu.
  useEffect(() => {
    if (!open) return;
    const at = document.activeElement;
    if (!at || at === document.body || !at.isConnected) focusFirst();
  }, [open, entries]);

  const onKey = (e: React.KeyboardEvent) => {
    if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      close(true);
    } else if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      const all = items();
      if (all.length === 0) return;
      const at = all.indexOf(document.activeElement as HTMLButtonElement);
      const step = e.key === "ArrowDown" ? 1 : -1;
      all[(at + step + all.length) % all.length].focus();
    }
  };

  return (
    <div className={className ? `action-menu ${className}` : "action-menu"} ref={root}>
      <button
        ref={trigger}
        type="button"
        className={`${triggerClass} action-menu-trigger`}
        aria-label={label}
        title={label}
        aria-haspopup="menu"
        aria-expanded={open}
        onClick={() => setOpen((o) => !o)}
      >
        {content}
      </button>
      {open && (
        <div ref={list} className="action-menu-list object" role="menu" aria-label={label} tabIndex={-1} onKeyDown={onKey}>
          {entries.map((e, i) => (
            <button
              key={e.key ?? i}
              type="button"
              role="menuitem"
              title={e.title}
              aria-disabled={e.disabled || undefined}
              onClick={() => {
                if (e.disabled) return;
                close(false);
                e.onSelect();
              }}
            >
              <span className="menu-label">{e.icon}{e.label}</span>
              {e.shortcut && <kbd>{keyLabel(e.shortcut)}</kbd>}
            </button>
          ))}
        </div>
      )}
    </div>
  );
}
