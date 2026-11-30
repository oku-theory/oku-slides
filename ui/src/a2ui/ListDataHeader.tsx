// The header of a list bound to a data: the data's name, the views sharing it, a picker over the
// data the list can switch to, and a note when the data is a query's (read-only). Names and view
// labels come from the deck: they are rendered as text only. The picker stays enabled over a
// query's data: rebinding edits the element, not the data.

import { t } from "../i18n";
import { Field, Select } from "../primitives";
import type { DataChoice } from "../chart/chartTypes";

/** A bound list's data, as the session sends it; `onBind` sends the picked data's id. */
export type ListData = {
  /** The data's name, unique in the deck: the current one among `choices` has it. */
  name: string;
  /** The views showing the data, this one included: the first ones, up to the session's cap. */
  views: readonly string[];
  /** How many views show the data, those past `views` included. */
  viewCount: number;
  /** The data the list can switch to, the current one included. */
  choices: readonly DataChoice[];
  readOnly: boolean;
  /** The cells their field refuses, which the slide leaves out: the first ones, up to a cap. */
  invalid: readonly CellRef[];
  /** How many cells their field refuses, those past `invalid` included. */
  invalidCount: number;
  onBind: (data: string) => Promise<boolean>;
};

/** A list cell: its row id and its column key. */
export type CellRef = { row: string; column: string };

/** A data's shown name: its label, else its name. */
const shown = (d: { name: string; label?: string }) => d.label ?? d.name;

export function ListDataHeader({ data }: { data: ListData }) {
  const current = data.choices.find((c) => c.name === data.name);
  const options = data.choices.map((c) => ({ value: c.id, label: shown(c) }));
  return (
    <div className="lt-data" role="group" aria-label={t("ui-list-data-header")} data-list-data>
      <span className="lt-data-name" data-list-data-name>{current ? shown(current) : data.name}</span>
      {data.viewCount > 1 && (
        <div className="a2ui-hint" data-list-shared>
          {t("ui-list-data-shared", { count: data.viewCount })}
          <ul className="lt-data-views">
            {data.views.map((v, i) => <li key={`${i}-${v}`}>{v}</li>)}
          </ul>
        </div>
      )}
      <div data-list-bind>
        <Field variant="note" label={t("ui-list-data-bind")}>
          <Select
            // Without the current data among the choices, nothing is picked rather than the first.
            value={current?.id ?? ""}
            options={current ? options : [{ value: "", label: "", disabled: true }, ...options]}
            disabled={data.choices.length < 2}
            onChange={(id) => id !== current?.id && void data.onBind(id)}
          />
        </Field>
      </div>
      {data.readOnly && <p className="a2ui-hint" data-list-read-only>{t("ui-list-data-read-only")}</p>}
    </div>
  );
}
