# Provenance

This page explains how every number in a report says where it came from — the
six provenance classes, how the terminal, the JSON and the web interface show
them, and the rule that a projection never reads as a count.

**On this page**

- [The six classes](#the-six-classes)
- [The rule](#the-rule)
- [Where provenance is shown](#where-provenance-is-shown)
- [How the JSON carries it](#how-the-json-carries-it)
- [How the contract is enforced](#how-the-contract-is-enforced)

## The six classes

Every numeric field of every machine-readable output carries one class:

| Class | Meaning |
|---|---|
| `github` | returned by GitHub, as returned |
| `local` | found in a clone |
| `projection` | computed by the projection rules — an estimate |
| `derived` | a statistic computed from other fields; it names its inputs |
| `config` | a setting you chose, such as the target |
| `meta` | a version, a count, an age or a duration |

A **derived** value is as reliable as the weakest input it names. When any of
its inputs is a projection, the derived value is itself classified as
`projection`, not `derived`: the uncertainty of the inputs cannot be smaller
than the uncertainty of the whole.

## The rule

A projection never reads as a count. The tool's whole purpose is to keep what
GitHub counted apart from what the clones hold and from what a model estimates,
so:

- an actual number is GitHub's, copied as returned — it is never repainted by a
  model or replaced by a projection;
- a projected number is always labelled as a projection, in every output;
- a number that rests on a degraded input is reported as unknown rather than as
  a pass or a failure — see [Completeness](completeness.md);
- a statistic names the classes it was computed from.

## Where provenance is shown

- **The terminal** labels projected numbers as projected — the `graph` legend
  says `p = projected`, `status` names the level model beside the target, and
  `plan` keeps `Actual`, `Unpushed`, `Pending`, `Certain` and `Projected` in
  separate columns so a derived figure never sits in a measured column.
- **The web interface** renders a provenance badge wherever a projected or
  derived number appears: the header's *Projected* badge names the level model,
  and the summary, day drawer and distribution panels carry a badge on each
  figure.
- **The JSON and CSV** carry the class on every number, as described below.

## How the JSON carries it

The `YearReport` document — what `contribmap export --format json` writes and
what `GET /api/year` returns — uses three mechanisms together:

1. **Layer containers.** Numbers inside `actual`, `api`, `local` and `projected`
   take that container's class: everything in `actual` and `api` is `github`,
   everything in `local` is `local`, everything in `projected` is `projection`.
2. **`Stat` wrappers.** A number outside a container — a summary statistic, a
   total, a share — is a `Stat`:

   ```json
   { "value": 59, "provenance": "projection", "from": ["meta", "github", "projection"] }
   ```

   `value` is the number, `provenance` its class, and `from` lists the classes
   it was computed from (present on derived and projected statistics).
3. **A registry for the rest.** The few numbers that are neither in a container
   nor a `Stat` — the schema version, the year, the target, the model's day
   counts and fits, the API's own audit numbers — are listed in a registry that
   maps a JSON path pattern to a class.

```sh
contribmap export --format json
```

A day looks like this (from a local-only fixture, reflowed for width):

```json
{
  "date": "2027-01-03",
  "role": "text",
  "local": { "on_remote_default_branch": 0, "unpushed": 1, "pending": 0,
             "unreflected": { "value": 0, "partial": false }, "uncertain": 1,
             "future": 0, "complete": false, "provenance": "local" },
  "projected": { "count": 1, "level": 1, "provenance": "projection",
                 "uncertain": 1, "incomplete": true, "commits_only": true },
  "target_status": "missing",
  "level_status": "below_top",
  "warnings": ["eligibility_uncertain"]
}
```

`local` carries `provenance: "local"`; `projected` carries
`provenance: "projection"` and its flags; `target_status` and `level_status`
are GitHub's vocabulary for the statuses described in
[Text days and the plan file](text-days-and-plans.md).

Every document also carries `schema_version: 1`, `generated_at` and — when
GitHub was read — `actual_fetched_at`. Breaking a JSON shape after 1.0.0
requires a `schema_version` bump.

## How the contract is enforced

The classification is not documentation, it is a test. A recursive contract test
serialises every report and API payload and walks it: a numeric leaf that is
neither inside a container, nor a `Stat`, nor matched by a registry entry fails
the test — and so does a registry entry that matches no number, so the registry
cannot go stale. The whole document is deterministic for equal inputs: maps are
ordered, lists are sorted, and the same run produces the same bytes.

## See also

- [The two layers](the-two-layers.md) — where `github`, `local` and `projection` numbers come from.
- [Completeness](completeness.md) — what an `unknown` figure means.
- [Output formats](../reference/output-formats.md) — the full JSON and CSV shapes.
- [The web interface](../guides/web-interface.md) — where the badges appear.
