// The deck's tags, under its data list in the side panel's Data tab (`deck-data` surface): each
// tag with its date, the one `PREVIOUS` reads and those whose history is missing here; a field
// tags the current version, and a removal is confirmed first.

import { useState } from "react";
import type { DataPanelAction } from "./dataActions";
import { locale, t, tPlain } from "./i18n";
import { Icon } from "./icons";
import { Button, IconButton } from "./primitives";
import { useConfirm } from "./useConfirm";

/** A tag of the deck, as the list shows it (`TagRow`, oku-slides-a2ui). */
export interface TagRow {
  id: string;
  name: string;
  /** When it was tagged, RFC 3339; absent when the host could not write it. */
  date?: string;
  /** False when this copy lacks the history it points to. */
  readable: boolean;
  /** The tag `PREVIOUS` reads now. */
  previous: boolean;
}

/** `date`, RFC 3339 (the schema checks it), in the interface's language. */
function tagDate(date: string): string {
  return new Intl.DateTimeFormat(locale(), { dateStyle: "medium", timeStyle: "short" }).format(new Date(date));
}

/** The tags and the field to add one; each gesture is sent as a panel action (`onAction`). */
export function TagListView({ rows, onAction }: { rows: readonly TagRow[]; onAction: (a: DataPanelAction) => void }) {
  const { confirm, dialog } = useConfirm();
  const [name, setName] = useState("");
  const add = () => {
    const wanted = name.trim();
    if (!wanted) return;
    onAction({ action: "tag-version", name: wanted });
    setName("");
  };
  const remove = async (row: TagRow) => {
    const question = { message: tPlain("ui-data-tags-remove", { name: row.name }), ok: tPlain("ui-data-remove"), danger: true };
    if (await confirm(question)) onAction({ action: "remove-tag", tag: row.id });
  };
  return (
    <section className="tag-list" aria-label={t("ui-data-tags-title")}>
      <h4 className="tag-list-title caption">{t("ui-data-tags-title")}</h4>
      <form
        className="tag-list-form"
        onSubmit={(e) => {
          e.preventDefault();
          add();
        }}
      >
        <input
          className="tag-list-name"
          value={name}
          aria-label={t("ui-data-tags-name")}
          placeholder={t("ui-data-tags-name")}
          onChange={(e) => setName(e.currentTarget.value)}
        />
        <Button ghost type="submit" className="tag-list-add">
          {Icon.add} {t("ui-data-tags-add")}
        </Button>
      </form>
      <ul className="tag-rows">
        {rows.map((row) => (
          <li key={row.id} className="tag-row" data-testid={`tag-row-${row.name}`}>
            <span className="tag-row-name">{row.name}</span>
            {row.date !== undefined && (
              <time className="tag-row-date a2ui-hint" dateTime={row.date}>{tagDate(row.date)}</time>
            )}
            {row.previous && <span className="tag-row-previous a2ui-badge tone-accent">{t("ui-data-tags-previous")}</span>}
            {!row.readable && <span className="tag-row-unreadable a2ui-badge tone-danger">{t("ui-data-tags-unreadable")}</span>}
            <IconButton
              className="token ghost tag-row-remove"
              label={t("ui-data-tags-remove", { name: row.name })}
              icon={Icon.trash}
              onClick={() => void remove(row)}
            />
          </li>
        ))}
      </ul>
      {dialog}
    </section>
  );
}
