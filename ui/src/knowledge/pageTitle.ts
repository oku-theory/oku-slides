// A knowledge page's title: the header's, else the body's leading level-1 heading, else the
// file name. A leading heading that repeats the title leaves the body, so it never shows twice.

/** A leading ATX level-1 heading (a setext one stays in the body): blank lines, up to three spaces, `#`, its text, closing `#`s. */
const LEADING_H1 = /^(?:[ \t]*\r?\n)*[ ]{0,3}#[ \t]+(.*?)(?:[ \t]+#+)?[ \t]*(?:\r?\n|$)/;

/** Characters that make a heading's source differ from its shown text. */
const MARKUP = /[*_`[\]<>\\~=&!]/;

/** The page's title and the body left to render. */
export interface PageTitle {
  title: string;
  body: string;
}

/**
 * The title of a page whose header title is `header` (`null` without one) and whose body is
 * `body`; `fallback` (the file name) when neither gives one. Only a plain heading (no inline
 * markup) is taken out of the body, as its source then reads as it shows.
 */
export function pageTitle(header: string | null, body: string, fallback: string): PageTitle {
  const lead = LEADING_H1.exec(body);
  const text = lead?.[1].trim() ?? "";
  // `# #` is an empty heading: its `#` closes it, it has no text.
  const plain = lead !== null && text !== "" && !/^#+$/.test(text) && !MARKUP.test(text);
  const rest = lead === null ? body : body.slice(lead[0].length);
  if (header !== null) return { title: header, body: plain && text === header.trim() ? rest : body };
  return plain ? { title: text, body: rest } : { title: fallback, body };
}
