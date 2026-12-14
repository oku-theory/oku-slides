// Kinds du pack intégré `base` (widgets) et espace de noms d'`essentiel` (layouts) ; mêmes valeurs
// que `oku_slides_core::kinds::base` et `oku_slides_core::kinds::essentiel`.

/** L'espace de noms du pack `base`. */
export const BASE_NAMESPACE = "base";
const PREFIX = `${BASE_NAMESPACE}/`;

/** Les widgets du pack `base`, par nom. */
export const BASE = {
  text: "base/text",
  card: "base/card",
  image: "base/image",
  shape: "base/shape",
  chart: "base/chart",
  table: "base/table",
  stack: "base/stack",
  icon: "base/icon",
  timeline: "base/timeline",
  process: "base/process",
  team: "base/team",
  "before-after": "base/before-after",
  stat: "base/stat",
  callout: "base/callout",
  bar: "base/bar",
  flow: "base/flow",
  compare: "base/compare",
  device: "base/device",
  gauge: "base/gauge",
} as const;

/** Le nom d'un widget de `base`. */
export type BaseName = keyof typeof BASE;

/** Le nom de base d'un kind `base/<nom>`, ou null. */
export function baseName(kind: string): BaseName | null {
  const name = kind.startsWith(PREFIX) ? kind.slice(PREFIX.length) : "";
  return Object.hasOwn(BASE, name) ? (name as BaseName) : null;
}

/** L'espace de noms du pack de layouts `essentiel`. */
export const ESSENTIEL_NAMESPACE = "essentiel";
