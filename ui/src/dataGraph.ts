// The deck's data lineage the data canvas draws (`data_graph` host read): each data, the slides
// showing them, which data each query reads, which slides show each data, and the deck's
// language. Validated with zod: names, labels, column names and titles are untrusted text, shown
// as text only.

import { z } from "zod";

const Id = z.string().min(1);
const Count = z.number().int().nonnegative();

const DataUserSchema = z.object({ slide: Id, element: Id, label: z.string() }).strict();

/** A data, as the data panel lists it, with its query's error and its version. */
const DataNodeSchema = z
  .object({
    id: Id,
    name: z.string(),
    label: z.string().optional(),
    kind: z.enum(["manual", "query"]),
    columns: Count,
    rows: Count,
    users: z.array(DataUserSchema).readonly(),
    state: z.enum(["pending", "ready", "failed"]).optional(),
    error: z.string().optional(),
    query_error: z.string().nullable(),
    // Its first column names, untrusted; none while a query has no result.
    column_names: z.array(z.string()).readonly(),
    // A u64 hash, as a decimal string: a JavaScript number does not hold it.
    version: z.string().regex(/^\d+$/),
  })
  .strict();

const GraphViewSchema = z
  .object({ element: Id, kind: z.enum(["table", "chart", "list"]), data: Id })
  .strict();

const SlideNodeSchema = z
  .object({
    slide: Id,
    number: z.number().int().positive(),
    title: z.string().nullable(),
    views: z.array(GraphViewSchema).readonly(),
  })
  .strict();

const VersionRefSchema = z.discriminatedUnion("kind", [
  z.object({ kind: z.literal("tag"), name: z.string() }).strict(),
  z.object({ kind: z.literal("previous") }).strict(),
]);

const ReadEdgeSchema = z.object({ from: Id, to: Id, at: VersionRefSchema.nullable() }).strict();

const ShowEdgeSchema = z.object({ data: Id, slide: Id, count: z.number().int().positive() }).strict();

/** The `data_graph` read: nodes in id order, slides in deck order, edges sorted. */
export const DataGraphSchema = z
  .object({
    data: z.array(DataNodeSchema).readonly(),
    slides: z.array(SlideNodeSchema).readonly(),
    reads: z.array(ReadEdgeSchema).readonly(),
    shows: z.array(ShowEdgeSchema).readonly(),
    // The deck's language, in which its sheets read and write numbers.
    lang: z.string().nullable(),
  })
  .strict();

export type DataGraph = z.infer<typeof DataGraphSchema>;
export type DataNode = DataGraph["data"][number];
export type SlideNode = DataGraph["slides"][number];
export type ReadEdge = DataGraph["reads"][number];
